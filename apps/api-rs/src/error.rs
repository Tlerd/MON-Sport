use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

#[derive(Debug)]
pub enum AppError {
    Http {
        status: StatusCode,
        body: Value,
    },
    TooManyRequests {
        retry_after: i64,
        message: &'static str,
    },
    Db(sqlx::Error),
}

impl AppError {
    pub fn message(status: StatusCode, message: &str) -> Self {
        Self::Http {
            status,
            body: json!({ "message": message }),
        }
    }

    pub fn conflict(message: &str) -> Self {
        Self::message(StatusCode::CONFLICT, message)
    }

    pub fn nestjs(status: StatusCode, error: &str, message: &str) -> Self {
        Self::Http {
            status,
            body: json!({
                "message": message,
                "error": error,
                "statusCode": status.as_u16(),
            }),
        }
    }

    pub fn bad_request(message: &str) -> Self {
        Self::nestjs(StatusCode::BAD_REQUEST, "Bad Request", message)
    }

    pub fn unauthorized(message: &str) -> Self {
        Self::nestjs(StatusCode::UNAUTHORIZED, "Unauthorized", message)
    }

    pub fn forbidden(message: &str) -> Self {
        Self::nestjs(StatusCode::FORBIDDEN, "Forbidden", message)
    }

    pub fn conflict_nestjs(message: &str) -> Self {
        Self::nestjs(StatusCode::CONFLICT, "Conflict", message)
    }

    pub fn not_found(message: &str) -> Self {
        Self::nestjs(StatusCode::NOT_FOUND, "Not Found", message)
    }

    pub fn too_many_requests(retry_after: i64, message: &'static str) -> Self {
        Self::TooManyRequests {
            retry_after,
            message,
        }
    }

    pub fn status(&self) -> StatusCode {
        match self {
            Self::Http { status, .. } => *status,
            Self::TooManyRequests { .. } => StatusCode::TOO_MANY_REQUESTS,
            Self::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::Db(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            Self::Http { status, body } => (status, Json(body)).into_response(),
            Self::TooManyRequests {
                retry_after,
                message,
            } => (
                StatusCode::TOO_MANY_REQUESTS,
                [(header::RETRY_AFTER, retry_after.to_string())],
                Json(json!({
                    "statusCode": 429,
                    "message": message,
                })),
            )
                .into_response(),
            Self::Db(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "message": "Internal server error" })),
            )
                .into_response(),
        }
    }
}
