use crate::error::AppError;
use crate::shared::messages::MSG_HOURS;

const HOURS_CONSTRAINT: &str = "Venue_hours_check";

pub fn is_hours_violation(error: &AppError) -> bool {
    matches!(
        error,
        AppError::Db(sqlx::Error::Database(db))
            if db.constraint() == Some(HOURS_CONSTRAINT) || db.message().contains(HOURS_CONSTRAINT)
    )
}

pub fn hours_to_bad_request(error: AppError) -> AppError {
    if is_hours_violation(&error) {
        AppError::bad_request(MSG_HOURS)
    } else {
        error
    }
}
