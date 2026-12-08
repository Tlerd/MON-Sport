use std::time::Duration;

use sqlx::Error;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

pub const HEALTH_TIMEOUT: Duration = Duration::from_secs(3);
const MAIN_TIMEOUT: Duration = Duration::from_secs(10);

fn options(url: &str) -> Result<PgConnectOptions, Error> {
    Ok(url
        .parse::<PgConnectOptions>()?
        .options([("TimeZone", "UTC")]))
}

pub fn main_pool(url: &str, max: u32) -> Result<PgPool, Error> {
    Ok(PgPoolOptions::new()
        .max_connections(max)
        .acquire_timeout(MAIN_TIMEOUT)
        .connect_lazy_with(options(url)?))
}

pub fn health_pool(url: &str, max: u32) -> Result<PgPool, Error> {
    Ok(PgPoolOptions::new()
        .max_connections(max)
        .acquire_timeout(HEALTH_TIMEOUT)
        .connect_lazy_with(options(url)?))
}
