use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{OwnerOnly, RoleGuard, SentJsonBody};
use crate::shared::account_input::validate_create_staff;
use crate::shared::admin_views::StaffView;
use crate::shared::convert::path_uuid;

use super::service;

pub async fn create_staff(
    RoleGuard(user, _): RoleGuard<OwnerOnly>,
    State(state): State<AppState>,
    Path(raw_venue): Path<String>,
    SentJsonBody(body): SentJsonBody,
) -> Result<(StatusCode, Json<StaffView>), AppError> {
    let venue_id = path_uuid(&raw_venue)?;
    let input = validate_create_staff(&body).map_err(AppError::bad_request)?;
    let view = service::create_staff(&state, venue_id, user.id, &input).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn list_staff(
    RoleGuard(user, _): RoleGuard<OwnerOnly>,
    State(state): State<AppState>,
    Path(raw_venue): Path<String>,
) -> Result<Json<Vec<StaffView>>, AppError> {
    let venue_id = path_uuid(&raw_venue)?;
    Ok(Json(
        service::list_staff(&state.db, venue_id, user.id).await?,
    ))
}

pub async fn lock_staff(
    RoleGuard(user, _): RoleGuard<OwnerOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<StaffView>, AppError> {
    let id = path_uuid(&raw_id)?;
    Ok(Json(service::lock_staff(&state, id, user.id).await?))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/owner/venues/{id}/staff",
            get(list_staff).post(create_staff),
        )
        .route("/api/owner/staff/{id}/lock", post(lock_staff))
}
