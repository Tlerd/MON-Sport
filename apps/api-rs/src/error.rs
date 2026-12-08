use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

#[derive(Debug)]
pub enum AppError {
    Http { status: StatusCode, body: Value },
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

    pub fn status(&self) -> StatusCode {
        match self {
            Self::Http { status, .. } => *status,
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
            Self::Db(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "message": "Internal server error" })),
            )
                .into_response(),
        }
    }
}
