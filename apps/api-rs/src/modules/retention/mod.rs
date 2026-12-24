use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use sqlx::PgPool;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::booking_time::DAY_MS;
use crate::shared::convert::instant_ms;
use crate::shared::oauth::OAUTH_CONNECTION_MAX_DAYS;

const PURGE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PurgeSummary {
    pub phone_otp: u64,
    pub dev_otp_outbox: u64,
    pub auth_throttle: u64,
    pub oauth_request: u64,
    pub auth_event: u64,
    pub data_request: u64,
    pub oauth_connection: u64,
}

pub async fn purge_expired(pool: &PgPool, clock: &dyn Clock) -> Result<PurgeSummary, AppError> {
    let now_ms = instant_ms(clock.now())?;
    let day_ms = i64::try_from(DAY_MS)
        .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Range error"))?;
    let day_ago_ms = now_ms - day_ms;

    let phone_otp = sqlx::query(
        r#"DELETE FROM "PhoneOtp"
           WHERE "expiresAt" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)"#,
    )
    .bind(now_ms)
    .execute(pool)
    .await?
    .rows_affected();

    let dev_otp_outbox = sqlx::query(
        r#"DELETE FROM "DevOtpOutbox"
           WHERE "createdAt" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)"#,
    )
    .bind(day_ago_ms)
    .execute(pool)
    .await?
    .rows_affected();

    let auth_throttle = sqlx::query(
        r#"DELETE FROM "AuthThrottle"
           WHERE "windowStart" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)"#,
    )
    .bind(day_ago_ms)
    .execute(pool)
    .await?
    .rows_affected();

    let oauth_request = sqlx::query(
        r#"DELETE FROM "OAuthRequest"
           WHERE "expiresAt" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)
             AND ("codeExpiresAt" IS NULL
                  OR "codeExpiresAt" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(now_ms)
    .execute(pool)
    .await?
    .rows_affected();

    let auth_event = sqlx::query(
        r#"DELETE FROM "AuthEvent"
           WHERE "at" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3) - interval '24 months'"#,
    )
    .bind(now_ms)
    .execute(pool)
    .await?
    .rows_affected();

    let data_request = sqlx::query(
        r#"DELETE FROM "DataRequest"
           WHERE "createdAt" < LEAST(
               to_timestamp($1::bigint::double precision / 1000)::timestamptz(3) - interval '36 months',
               now() - interval '36 months'
           )"#,
    )
    .bind(now_ms)
    .execute(pool)
    .await?
    .rows_affected();

    let oauth_max_ago_ms = now_ms - OAUTH_CONNECTION_MAX_DAYS * day_ms;
    let oauth_connection = sqlx::query(
        r#"DELETE FROM "OAuthConnection"
           WHERE "createdAt" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)
              OR "revokedAt" < to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
              OR ("accessExpiresAt" < to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
                  AND ("refreshExpiresAt" IS NULL
                       OR "refreshExpiresAt" < to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)))"#,
    )
    .bind(oauth_max_ago_ms)
    .bind(day_ago_ms)
    .execute(pool)
    .await?
    .rows_affected();

    Ok(PurgeSummary {
        phone_otp,
        dev_otp_outbox,
        auth_throttle,
        oauth_request,
        auth_event,
        data_request,
        oauth_connection,
    })
}

pub fn start_retention_purge(
    pool: PgPool,
    clock: Arc<dyn Clock>,
    mut stop: watch::Receiver<bool>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while !*stop.borrow() {
            if let Err(err) = purge_expired(&pool, clock.as_ref()).await {
                eprintln!("Retention purge failed: {err:?}");
            }
            tokio::select! {
                _ = stop.wait_for(|stopping| *stopping) => break,
                () = tokio::time::sleep(PURGE_INTERVAL) => {}
            }
        }
    })
}
