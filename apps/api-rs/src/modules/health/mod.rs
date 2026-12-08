use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::app::AppState;

#[derive(Serialize)]
struct HealthBody {
    status: &'static str,
    db: &'static str,
}

async fn is_up(state: &AppState) -> bool {
    let query = sqlx::query("SELECT 1").execute(&state.health_pool);
    matches!(
        tokio::time::timeout(super::database::HEALTH_TIMEOUT, query).await,
        Ok(Ok(_))
    )
}

pub async fn get(State(state): State<AppState>) -> Response {
    if is_up(&state).await {
        Json(HealthBody {
            status: "ok",
            db: "up",
        })
        .into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthBody {
                status: "error",
                db: "down",
            }),
        )
            .into_response()
    }
}
