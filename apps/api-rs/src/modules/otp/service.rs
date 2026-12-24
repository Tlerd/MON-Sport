use std::sync::Arc;

use axum::http::StatusCode;
use rand::Rng;
use rand::rngs::OsRng;
use sqlx::{PgConnection, PgPool};
use subtle::ConstantTimeEq;

use super::config::OtpConfig;
use super::counters::{count_phone_and_day, decrement};
use super::sender::deliver;
use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::ThrottleService;
use crate::modules::auth::session::{hmac_sha256, keyed_digest};
use crate::modules::database::Clock;
use crate::shared::booking_time::{DAY_MS, to_unix_ms, vn_date_string};
use crate::shared::messages::{MSG_OTP_EXPIRED, MSG_OTP_SEND_FAILED, MSG_OTP_WRONG};

const CODE_TTL_MS: i64 = 5 * 60_000;
const RESEND_MS: i64 = 60_000;
const MAX_ATTEMPTS: i32 = 5;

#[derive(Clone, Default)]
pub struct OtpState {
    config: Arc<OtpConfig>,
    #[cfg(feature = "test-hooks")]
    test_config: Arc<std::sync::Mutex<Option<Arc<OtpConfig>>>>,
}

impl OtpState {
    pub fn new(config: OtpConfig) -> Self {
        Self {
            config: Arc::new(config),
            #[cfg(feature = "test-hooks")]
            test_config: Arc::default(),
        }
    }

    #[cfg(not(feature = "test-hooks"))]
    pub fn config(&self) -> Arc<OtpConfig> {
        self.config.clone()
    }

    #[cfg(feature = "test-hooks")]
    pub fn config(&self) -> Arc<OtpConfig> {
        let test = self.test_config.lock().ok().and_then(|test| test.clone());
        test.unwrap_or_else(|| self.config.clone())
    }

    #[cfg(feature = "test-hooks")]
    pub fn server_config(&self) -> Arc<OtpConfig> {
        self.config.clone()
    }

    #[cfg(feature = "test-hooks")]
    pub fn set_test_config(&self, config: Option<OtpConfig>) {
        if let Ok(mut test) = self.test_config.lock() {
            *test = config.map(Arc::new);
        }
    }
}

pub fn code_hash(secret: &str, phone: &str, code: &str) -> Option<String> {
    let key = hmac_sha256(secret.as_bytes(), b"otp")?;
    let digest = hmac_sha256(&key, format!("{phone}:{code}").as_bytes())?;
    Some(hex::encode(digest))
}

fn internal() -> AppError {
    AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
}

fn bad_code(message: &str) -> AppError {
    AppError::plain(StatusCode::BAD_REQUEST, message)
}

fn same_hash(stored: &str, expected: &str) -> bool {
    match (hex::decode(stored), hex::decode(expected)) {
        (Ok(stored), Ok(expected)) => bool::from(stored.ct_eq(&expected)),
        _ => false,
    }
}

#[derive(Clone)]
pub struct OtpService {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    secret: Arc<str>,
    config: Arc<OtpConfig>,
}

impl OtpService {
    pub fn new(
        pool: PgPool,
        clock: Arc<dyn Clock>,
        secret: Arc<str>,
        config: Arc<OtpConfig>,
    ) -> Self {
        Self {
            pool,
            clock,
            secret,
            config,
        }
    }

    pub fn from_state(state: &AppState) -> Self {
        Self::new(
            state.db.clone(),
            state.clock.clone(),
            state.auth.session_secret.clone(),
            state.otp.config(),
        )
    }

    pub async fn issue(&self, phone: &str, purpose: &str) -> Result<i64, AppError> {
        let service = self.clone();
        let (phone, purpose) = (phone.to_owned(), purpose.to_owned());
        tokio::spawn(async move { service.issue_now(&phone, &purpose).await })
            .await
            .map_err(|_| internal())?
    }

    async fn issue_now(&self, phone: &str, purpose: &str) -> Result<i64, AppError> {
        let code = format!("{:06}", OsRng.gen_range(0..1_000_000_u32));
        let hash = code_hash(&self.secret, phone, &code).ok_or_else(internal)?;
        let phone_key = keyed_digest(&self.secret, phone).ok_or_else(internal)?;
        let now_ms = self.now_ms()?;
        let counted = self
            .reserve(phone, &phone_key, purpose, &hash, now_ms)
            .await?;

        if let Err(error) = self.cleanup(now_ms).await {
            eprintln!("Cleanup failed: {error:?}");
        }

        if !deliver(&self.pool, &self.config.provider, phone, &code).await {
            if let Err(error) = self.release(&phone_key, purpose, &hash, &counted).await {
                eprintln!("Rollback after send failure failed: {error:?}");
            }
            return Err(AppError::plain(
                StatusCode::SERVICE_UNAVAILABLE,
                MSG_OTP_SEND_FAILED,
            ));
        }
        Ok(RESEND_MS / 1000)
    }

    async fn reserve(
        &self,
        phone: &str,
        phone_key: &str,
        purpose: &str,
        hash: &str,
        now_ms: i64,
    ) -> Result<Vec<String>, AppError> {
        let day = vn_date_string(self.clock.now()).ok_or_else(internal)?;
        let throttle = self.throttle();
        let mut tx = self.pool.begin().await?;
        let stored: Option<i32> = sqlx::query_scalar(
            r#"INSERT INTO "PhoneOtp" ("phoneKey", purpose, "codeHash", attempts, "sentAt", "expiresAt")
               VALUES ($1, $2, $3, 0, to_timestamp($4::bigint::double precision / 1000)::timestamptz(3), to_timestamp($5::bigint::double precision / 1000)::timestamptz(3))
               ON CONFLICT ("phoneKey", purpose) DO UPDATE SET
                 "codeHash" = EXCLUDED."codeHash",
                 attempts = 0,
                 "sentAt" = EXCLUDED."sentAt",
                 "expiresAt" = EXCLUDED."expiresAt"
               WHERE "PhoneOtp"."sentAt" <= to_timestamp($6::bigint::double precision / 1000)::timestamptz(3)
               RETURNING 1"#,
        )
        .bind(phone_key)
        .bind(purpose)
        .bind(hash)
        .bind(now_ms)
        .bind(now_ms + CODE_TTL_MS)
        .bind(now_ms - RESEND_MS)
        .fetch_optional(&mut *tx)
        .await?;

        if stored.is_none() {
            let sent_ms: Option<i64> = sqlx::query_scalar(
                r#"SELECT (EXTRACT(EPOCH FROM "sentAt") * 1000)::bigint FROM "PhoneOtp" WHERE "phoneKey" = $1 AND purpose = $2"#,
            )
            .bind(phone_key)
            .bind(purpose)
            .fetch_optional(&mut *tx)
            .await?;
            let wait_ms = sent_ms.unwrap_or(now_ms) + RESEND_MS - now_ms;
            return Err(AppError::otp_throttled(
                (wait_ms + 999).div_euclid(1000).max(1),
            ));
        }

        let cap = self.config.daily_cap;
        let counted = count_phone_and_day(&mut tx, &throttle, phone, cap, now_ms, &day).await?;
        tx.commit().await?;
        Ok(counted)
    }

    async fn cleanup(&self, now_ms: i64) -> Result<(), AppError> {
        let day_ms = i64::try_from(DAY_MS).map_err(|_| internal())?;
        sqlx::query(
            r#"DELETE FROM "PhoneOtp" WHERE "expiresAt" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)"#,
        )
        .bind(now_ms - day_ms)
        .execute(&self.pool)
        .await?;
        self.throttle().cleanup_old().await
    }

    async fn release(
        &self,
        phone_key: &str,
        purpose: &str,
        hash: &str,
        counted: &[String],
    ) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;
        delete_row(&mut tx, phone_key, purpose, hash).await?;
        decrement(&mut tx, counted).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn verify_code(
        &self,
        phone: &str,
        purpose: &str,
        code: &str,
    ) -> Result<String, AppError> {
        let phone_key = keyed_digest(&self.secret, phone).ok_or_else(internal)?;
        let now_ms = self.now_ms()?;
        let row: Option<(String, i32)> = sqlx::query_as(
            r#"UPDATE "PhoneOtp" SET attempts = attempts + 1
               WHERE "phoneKey" = $1
                 AND purpose = $2
                 AND attempts < $3
                 AND "expiresAt" > to_timestamp($4::bigint::double precision / 1000)::timestamptz(3)
               RETURNING "codeHash"::text, attempts"#,
        )
        .bind(&phone_key)
        .bind(purpose)
        .bind(MAX_ATTEMPTS)
        .bind(now_ms)
        .fetch_optional(&self.pool)
        .await?;
        let (stored, attempts) = row.ok_or_else(|| bad_code(MSG_OTP_EXPIRED))?;

        let expected = code_hash(&self.secret, phone, code).ok_or_else(internal)?;
        if !same_hash(&stored, &expected) {
            if attempts >= MAX_ATTEMPTS {
                let mut conn = self.pool.acquire().await?;
                delete_row(&mut conn, &phone_key, purpose, &stored).await?;
            }
            return Err(bad_code(MSG_OTP_WRONG));
        }
        Ok(stored)
    }

    pub async fn delete_code(
        &self,
        conn: &mut PgConnection,
        phone: &str,
        purpose: &str,
        hash: &str,
    ) -> Result<(), AppError> {
        let phone_key = keyed_digest(&self.secret, phone).ok_or_else(internal)?;
        if delete_row(conn, &phone_key, purpose, hash).await? == 0 {
            return Err(bad_code(MSG_OTP_EXPIRED));
        }
        Ok(())
    }

    fn throttle(&self) -> ThrottleService<'_> {
        ThrottleService::new(&self.pool, self.clock.as_ref(), &self.secret)
    }

    fn now_ms(&self) -> Result<i64, AppError> {
        i64::try_from(to_unix_ms(self.clock.now())).map_err(|_| internal())
    }
}

async fn delete_row(
    conn: &mut PgConnection,
    phone_key: &str,
    purpose: &str,
    hash: &str,
) -> Result<u64, AppError> {
    let deleted = sqlx::query(
        r#"DELETE FROM "PhoneOtp" WHERE "phoneKey" = $1 AND purpose = $2 AND "codeHash" = $3"#,
    )
    .bind(phone_key)
    .bind(purpose)
    .bind(hash)
    .execute(conn)
    .await?;
    Ok(deleted.rows_affected())
}
