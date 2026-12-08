use axum::http::StatusCode;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AppError;
use crate::shared::availability::is_valid_nestjs_uuid;
use crate::shared::booking_time::{format_ms_iso, to_unix_ms};
use crate::shared::messages::MSG_INVALID;

pub fn instant_ms(at: OffsetDateTime) -> Result<i64, AppError> {
    i64::try_from(to_unix_ms(at))
        .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Clock out of range"))
}

pub fn iso_from_ms(ms: i64) -> Result<String, AppError> {
    format_ms_iso(i128::from(ms))
        .ok_or_else(|| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Time out of range"))
}

pub fn iso_from_ms_opt(ms: Option<i64>) -> Result<Option<String>, AppError> {
    ms.map(iso_from_ms).transpose()
}

pub fn path_uuid(raw: &str) -> Result<Uuid, AppError> {
    if !is_valid_nestjs_uuid(raw) {
        return Err(AppError::bad_request(MSG_INVALID));
    }
    Uuid::parse_str(raw).map_err(|_| AppError::bad_request(MSG_INVALID))
}

pub fn db_uuid(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|err| AppError::Db(sqlx::Error::Decode(Box::new(err))))
}

pub fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}
