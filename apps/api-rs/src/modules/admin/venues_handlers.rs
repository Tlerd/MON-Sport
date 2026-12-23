use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{AdminOnly, JsonBody, RoleGuard, SentJsonBody};
use crate::shared::admin_views::AdminVenueView;
use crate::shared::booking::CourtView;
use crate::shared::convert::path_uuid;
use crate::shared::venue_input::{
    validate_court_input, validate_court_update, validate_venue_input, validate_venue_update,
};

use super::db_errors::hours_to_bad_request;
use super::venues_db;

pub async fn list(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
) -> Result<Json<Vec<AdminVenueView>>, AppError> {
    Ok(Json(venues_db::list(&state.db).await?))
}

pub async fn create(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<AdminVenueView>), AppError> {
    let input = validate_venue_input(&body).map_err(AppError::bad_request)?;
    let view = venues_db::create(&state.db, &input).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn update(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    SentJsonBody(body): SentJsonBody,
) -> Result<Json<AdminVenueView>, AppError> {
    let id = path_uuid(&raw_id)?;
    let patch = validate_venue_update(&body).map_err(AppError::bad_request)?;
    let view = venues_db::update(&state, id, &patch)
        .await
        .map_err(hours_to_bad_request)?;
    Ok(Json(view))
}

pub async fn add_court(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, Json<CourtView>), AppError> {
    let venue_id = path_uuid(&raw_id)?;
    let input = validate_court_input(&body).map_err(AppError::bad_request)?;
    let view = venues_db::add_court(&state.db, venue_id, &input).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn update_court(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    SentJsonBody(body): SentJsonBody,
) -> Result<Json<CourtView>, AppError> {
    let id = path_uuid(&raw_id)?;
    let patch = validate_court_update(&body).map_err(AppError::bad_request)?;
    Ok(Json(venues_db::update_court(&state.db, id, &patch).await?))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/admin/venues", get(list).post(create))
        .route("/api/admin/venues/{id}", patch(update))
        .route("/api/admin/venues/{id}/courts", post(add_court))
        .route("/api/admin/courts/{id}", patch(update_court))
}
