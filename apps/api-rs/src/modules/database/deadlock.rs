use std::future::Future;

use sqlx::Error;

use crate::error::AppError;

const DEADLOCK: &str = "40P01";
const EXCLUSION: &str = "23P01";

fn has_state(error: &Error, state: &str) -> bool {
    matches!(error, Error::Database(db) if db.code().as_deref() == Some(state))
}

pub fn is_deadlock(error: &Error) -> bool {
    has_state(error, DEADLOCK)
}

pub fn is_exclusion_violation(error: &Error) -> bool {
    has_state(error, EXCLUSION)
}

pub async fn retry_on_deadlock<T, F, Fut>(
    mut work: F,
    busy_message: Option<&str>,
) -> Result<T, AppError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, Error>>,
{
    match work().await {
        Ok(value) => return Ok(value),
        Err(error) if !is_deadlock(&error) => return Err(error.into()),
        Err(_) => {}
    }
    match work().await {
        Ok(value) => Ok(value),
        Err(again) => match busy_message {
            Some(message) if is_deadlock(&again) => Err(AppError::conflict(message)),
            _ => Err(again.into()),
        },
    }
}

pub async fn conflict_on_deadlock<T, F, Fut>(work: F, busy_message: &str) -> Result<T, AppError>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T, Error>>,
{
    match work().await {
        Ok(value) => Ok(value),
        Err(error) if is_deadlock(&error) => Err(AppError::conflict(busy_message)),
        Err(error) => Err(error.into()),
    }
}
