use axum::http::StatusCode;
use sqlx::PgConnection;

use crate::error::AppError;
use crate::modules::auth::{ThrottleCounter, ThrottleService};
use crate::shared::messages::MSG_OTP_SEND_FAILED;

pub(super) async fn count_phone_and_day(
    conn: &mut PgConnection,
    throttle: &ThrottleService<'_>,
    phone: &str,
    daily_cap: f64,
    now_ms: i64,
    day: &str,
) -> Result<Vec<String>, AppError> {
    let refused = throttle
        .hit_on(&mut *conn, ThrottleCounter::OtpPhone, phone, None)
        .await?;
    if let Some(retry_after) = refused {
        return Err(AppError::otp_throttled(retry_after));
    }

    let day_key = format!("otp-day:{day}");
    let count: i32 = sqlx::query_scalar(
        r#"INSERT INTO "AuthThrottle" (key, count, "windowStart") VALUES ($1, 1, to_timestamp($2::bigint::double precision / 1000)::timestamptz(3))
           ON CONFLICT (key) DO UPDATE SET count = LEAST("AuthThrottle".count + 1, 1000000)
           RETURNING count"#,
    )
    .bind(&day_key)
    .bind(now_ms)
    .fetch_one(conn)
    .await?;
    if f64::from(count) > daily_cap {
        eprintln!("otp daily cap reached");
        return Err(AppError::plain(
            StatusCode::SERVICE_UNAVAILABLE,
            MSG_OTP_SEND_FAILED,
        ));
    }

    Ok(vec![
        throttle.key(ThrottleCounter::OtpPhone, phone)?,
        day_key,
    ])
}

pub(super) async fn decrement(conn: &mut PgConnection, keys: &[String]) -> Result<(), AppError> {
    for key in keys {
        sqlx::query(r#"UPDATE "AuthThrottle" SET count = GREATEST(count - 1, 0) WHERE key = $1"#)
            .bind(key)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}
