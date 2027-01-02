use std::net::Ipv6Addr;

use axum::http::StatusCode;
use sqlx::{PgExecutor, PgPool};

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::booking_time::{DAY_MS, to_unix_ms};

use super::session::keyed_digest;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrottleCounter {
    LoginPhone,
    LoginIp,
    RegisterIp,
    OtpIp,
    OtpSub,
    OtpPhone,
    CompleteIp,
    CompleteSub,
    McpCall,
    McpWrite,
    OAuthAuthorizeIp,
    OAuthTokenIp,
    WriteIp,
    WriteCaller,
}

impl ThrottleCounter {
    pub const fn spec(self) -> (&'static str, i32, i64) {
        match self {
            Self::LoginPhone => ("login-phone", 10, 15 * MINUTE_MS),
            Self::LoginIp => ("login-ip", 30, 15 * MINUTE_MS),
            Self::RegisterIp => ("register-ip", 20, HOUR_MS),
            Self::OtpIp => ("otp-ip", 10, HOUR_MS),
            Self::OtpSub => ("otp-sub", 5, HOUR_MS),
            Self::OtpPhone => ("otp-phone", 5, HOUR_MS),
            Self::CompleteIp => ("complete-ip", 30, 15 * MINUTE_MS),
            Self::CompleteSub => ("complete-sub", 25, HOUR_MS),
            Self::McpCall => ("mcp-call", 60, MINUTE_MS),
            Self::McpWrite => ("mcp-write", 10, MINUTE_MS),
            Self::OAuthAuthorizeIp => ("oauth-authorize-ip", 60, MINUTE_MS),
            Self::OAuthTokenIp => ("oauth-token-ip", 60, MINUTE_MS),
            Self::WriteIp => ("write-ip", 300, MINUTE_MS),
            Self::WriteCaller => ("write-caller", 60, MINUTE_MS),
        }
    }
}

fn parse_mapped_ipv4(ip: &str) -> Option<&str> {
    let prefix = ip.get(..7)?;
    if !prefix.eq_ignore_ascii_case("::ffff:") {
        return None;
    }
    let rest = ip.get(7..)?;
    let mut parts = rest.split('.');
    for _ in 0..4 {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    if parts.next().is_some() {
        return None;
    }
    Some(rest)
}

pub fn ip_bucket(ip: Option<&str>) -> String {
    let Some(ip) = ip.filter(|s| !s.is_empty()) else {
        return "unknown".to_owned();
    };
    if let Some(v4) = parse_mapped_ipv4(ip) {
        return v4.to_owned();
    }
    let address = ip.split('%').next().unwrap_or(ip);
    let Ok(v6) = address.parse::<Ipv6Addr>() else {
        return address.to_owned();
    };
    let s = v6.segments();
    format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
}

#[derive(sqlx::FromRow)]
struct HitRow {
    count: i32,
    #[sqlx(rename = "windowStartMs")]
    window_start_ms: i64,
}

pub struct ThrottleService<'a> {
    pool: &'a PgPool,
    clock: &'a dyn Clock,
    secret: &'a str,
}

impl<'a> ThrottleService<'a> {
    pub fn new(pool: &'a PgPool, clock: &'a dyn Clock, secret: &'a str) -> Self {
        Self {
            pool,
            clock,
            secret,
        }
    }

    pub fn key(&self, counter: ThrottleCounter, value: &str) -> Result<String, AppError> {
        let (name, _, _) = counter.spec();
        let digest = keyed_digest(self.secret, value)
            .ok_or_else(|| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Digest failed"))?;
        Ok(format!("{name}:{digest}"))
    }

    fn now_ms(&self) -> Result<i64, AppError> {
        i64::try_from(to_unix_ms(self.clock.now()))
            .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Clock out of range"))
    }

    pub async fn consume_login(
        &self,
        phone: &str,
        ip: Option<&str>,
    ) -> Result<Option<i64>, AppError> {
        let bucket = ip_bucket(ip);
        let mut retry_after = self.hit(ThrottleCounter::LoginIp, &bucket).await?;
        if retry_after.is_none() {
            retry_after = self.hit(ThrottleCounter::LoginPhone, phone).await?;
        }
        self.cleanup_old().await?;
        Ok(retry_after)
    }

    pub async fn login_succeeded(&self, phone: &str) -> Result<(), AppError> {
        let key = self.key(ThrottleCounter::LoginPhone, phone)?;
        sqlx::query(r#"DELETE FROM "AuthThrottle" WHERE key = $1"#)
            .bind(key)
            .execute(self.pool)
            .await?;
        Ok(())
    }

    pub async fn consume_register(&self, ip: Option<&str>) -> Result<Option<i64>, AppError> {
        let bucket = ip_bucket(ip);
        let retry_after = self.hit(ThrottleCounter::RegisterIp, &bucket).await?;
        self.cleanup_old().await?;
        Ok(retry_after)
    }

    pub async fn consume_otp_request(
        &self,
        ip: Option<&str>,
        sub: &str,
    ) -> Result<Option<i64>, AppError> {
        self.consume_ip_and_sub(ThrottleCounter::OtpIp, ThrottleCounter::OtpSub, ip, sub)
            .await
    }

    pub async fn consume_google_complete(
        &self,
        ip: Option<&str>,
        sub: &str,
    ) -> Result<Option<i64>, AppError> {
        let (by_ip, by_sub) = (ThrottleCounter::CompleteIp, ThrottleCounter::CompleteSub);
        self.consume_ip_and_sub(by_ip, by_sub, ip, sub).await
    }

    async fn consume_ip_and_sub(
        &self,
        by_ip: ThrottleCounter,
        by_sub: ThrottleCounter,
        ip: Option<&str>,
        sub: &str,
    ) -> Result<Option<i64>, AppError> {
        let mut retry_after = self.hit(by_ip, &ip_bucket(ip)).await?;
        if retry_after.is_none() {
            retry_after = self.hit(by_sub, sub).await?;
        }
        self.cleanup_old().await?;
        Ok(retry_after)
    }

    pub async fn otp_request_blocked(
        &self,
        ip: Option<&str>,
        sub: &str,
    ) -> Result<Option<i64>, AppError> {
        let bucket = ip_bucket(ip);
        let now_ms = self.now_ms()?;
        for (counter, value) in [
            (ThrottleCounter::OtpIp, bucket.as_str()),
            (ThrottleCounter::OtpSub, sub),
        ] {
            let (_, max, window_ms) = counter.spec();
            let row: Option<HitRow> = sqlx::query_as(
                r#"SELECT count, (EXTRACT(EPOCH FROM "windowStart") * 1000)::bigint AS "windowStartMs" FROM "AuthThrottle" WHERE key = $1"#,
            )
            .bind(self.key(counter, value)?)
            .fetch_optional(self.pool)
            .await?;
            if let Some(row) = row
                && row.window_start_ms + window_ms > now_ms
                && row.count >= max
            {
                return Ok(Some(seconds_up(row.window_start_ms + window_ms - now_ms)));
            }
        }
        Ok(None)
    }

    pub async fn cleanup_old(&self) -> Result<(), AppError> {
        let now_ms = self.now_ms()?;
        let day_ms = i64::try_from(DAY_MS)
            .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Range error"))?;
        let cutoff_ms = now_ms - day_ms;
        sqlx::query(
            r#"DELETE FROM "AuthThrottle" WHERE "windowStart" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)"#,
        )
        .bind(cutoff_ms)
        .execute(self.pool)
        .await?;
        Ok(())
    }

    pub async fn hit(
        &self,
        counter: ThrottleCounter,
        value: &str,
    ) -> Result<Option<i64>, AppError> {
        self.hit_with_max(counter, value, None).await
    }

    pub async fn hit_with_max(
        &self,
        counter: ThrottleCounter,
        value: &str,
        max_override: Option<i32>,
    ) -> Result<Option<i64>, AppError> {
        self.hit_on(self.pool, counter, value, max_override).await
    }

    pub async fn hit_on<'e>(
        &self,
        executor: impl PgExecutor<'e>,
        counter: ThrottleCounter,
        value: &str,
        max_override: Option<i32>,
    ) -> Result<Option<i64>, AppError> {
        let (_, default_max, window_ms) = counter.spec();
        let max = max_override.unwrap_or(default_max);
        let now_ms = self.now_ms()?;
        let cutoff_ms = now_ms - window_ms;
        let key = self.key(counter, value)?;
        let row: HitRow = sqlx::query_as(
            r#"INSERT INTO "AuthThrottle" (key, count, "windowStart") VALUES ($1, 1, to_timestamp($2::bigint::double precision / 1000)::timestamptz(3))
               ON CONFLICT (key) DO UPDATE SET
                 count = CASE WHEN "AuthThrottle"."windowStart" <= to_timestamp($3::bigint::double precision / 1000)::timestamptz(3) THEN 1 ELSE LEAST("AuthThrottle".count + 1, 1000000) END,
                 "windowStart" = CASE WHEN "AuthThrottle"."windowStart" <= to_timestamp($3::bigint::double precision / 1000)::timestamptz(3) THEN to_timestamp($2::bigint::double precision / 1000)::timestamptz(3) ELSE "AuthThrottle"."windowStart" END
               RETURNING count, (EXTRACT(EPOCH FROM "windowStart") * 1000)::bigint AS "windowStartMs""#,
        )
        .bind(key)
        .bind(now_ms)
        .bind(cutoff_ms)
        .fetch_one(executor)
        .await?;

        if row.count <= max {
            return Ok(None);
        }
        Ok(Some(seconds_up(row.window_start_ms + window_ms - now_ms)))
    }
}

fn seconds_up(millis: i64) -> i64 {
    (millis.saturating_add(999) / 1000).max(1)
}
