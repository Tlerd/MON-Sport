use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{Connection, Error};

pub const HEALTH_TIMEOUT: Duration = Duration::from_secs(3);
pub const IDLE_PING_THRESHOLD: Duration = Duration::from_secs(30);
const MAIN_TIMEOUT: Duration = Duration::from_secs(10);

pub fn should_ping_idle(idle_for: Duration) -> bool {
    idle_for > IDLE_PING_THRESHOLD
}

fn options(url: &str) -> Result<PgConnectOptions, Error> {
    Ok(url
        .parse::<PgConnectOptions>()?
        .options([("TimeZone", "UTC")]))
}

pub fn main_pool(url: &str, max: u32) -> Result<PgPool, Error> {
    Ok(PgPoolOptions::new()
        .max_connections(max)
        .acquire_timeout(MAIN_TIMEOUT)
        .test_before_acquire(false)
        .before_acquire(|conn, meta| {
            Box::pin(
                async move { Ok(!(should_ping_idle(meta.idle_for) && conn.ping().await.is_err())) },
            )
        })
        .connect_lazy_with(options(url)?))
}

pub fn health_pool(url: &str, max: u32) -> Result<PgPool, Error> {
    Ok(PgPoolOptions::new()
        .max_connections(max)
        .acquire_timeout(HEALTH_TIMEOUT)
        .connect_lazy_with(options(url)?))
}
