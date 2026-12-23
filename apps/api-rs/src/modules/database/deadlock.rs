use std::future::Future;

use sqlx::Error;

use crate::error::AppError;

const DEADLOCK: &str = "40P01";
const EXCLUSION: &str = "23P01";
const UNIQUE: &str = "23505";

fn has_state(error: &Error, state: &str) -> bool {
    matches!(error, Error::Database(db) if db.code().as_deref() == Some(state))
}

pub fn is_deadlock(error: &Error) -> bool {
    has_state(error, DEADLOCK)
}

pub fn is_exclusion_violation(error: &Error) -> bool {
    has_state(error, EXCLUSION)
}

pub fn is_unique_violation(error: &Error) -> bool {
    has_state(error, UNIQUE)
}

pub fn is_app_unique_violation(error: &AppError) -> bool {
    matches!(error, AppError::Db(db) if is_unique_violation(db))
}

fn is_app_deadlock(error: &AppError) -> bool {
    matches!(error, AppError::Db(db) if is_deadlock(db))
}

pub async fn retry_on_deadlock<T, E, F, Fut>(
    mut work: F,
    busy_message: Option<&str>,
) -> Result<T, AppError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    E: Into<AppError>,
{
    match work().await.map_err(Into::into) {
        Ok(value) => return Ok(value),
        Err(error) if !is_app_deadlock(&error) => return Err(error),
        Err(_) => {}
    }
    match work().await.map_err(Into::into) {
        Ok(value) => Ok(value),
        Err(again) => match busy_message {
            Some(message) if is_app_deadlock(&again) => Err(AppError::conflict_nestjs(message)),
            _ => Err(again),
        },
    }
}

pub async fn conflict_on_deadlock<T, E, F, Fut>(work: F, busy_message: &str) -> Result<T, AppError>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    E: Into<AppError>,
{
    match work().await.map_err(Into::into) {
        Ok(value) => Ok(value),
        Err(error) if is_app_deadlock(&error) => Err(AppError::conflict_nestjs(busy_message)),
        Err(error) => Err(error),
    }
}
