use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, patch};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::admin::db_errors::hours_to_bad_request;
use crate::modules::auth::{JsonBody, OwnerOnly, OwnerOrStaff, RoleGuard};
use crate::shared::booking::{CourtView, VenueView};
use crate::shared::convert::path_uuid;
use crate::shared::venue_input::{validate_owner_court_update, validate_owner_venue_update};

use super::owner_service;

pub async fn mine(
    RoleGuard(user, _): RoleGuard<OwnerOrStaff>,
    State(state): State<AppState>,
) -> Result<Json<Vec<VenueView>>, AppError> {
    let scope = owner_service::scope_of(&user)?;
    Ok(Json(owner_service::list_mine(&state.db, scope).await?))
}

pub async fn update_venue(
    RoleGuard(user, _): RoleGuard<OwnerOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<VenueView>, AppError> {
    let id = path_uuid(&raw_id)?;
    let patch = validate_owner_venue_update(&body).map_err(AppError::bad_request)?;
    let view = owner_service::update_venue(&state.db, user.id, id, &patch)
        .await
        .map_err(hours_to_bad_request)?;
    Ok(Json(view))
}

pub async fn update_court(
    RoleGuard(user, _): RoleGuard<OwnerOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    JsonBody(body): JsonBody,
) -> Result<Json<CourtView>, AppError> {
    let id = path_uuid(&raw_id)?;
    let patch = validate_owner_court_update(&body).map_err(AppError::bad_request)?;
    let view = owner_service::update_court(&state.db, user.id, id, &patch).await?;
    Ok(Json(view))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/owner/venues", get(mine))
        .route("/api/owner/venues/{id}", patch(update_venue))
        .route("/api/owner/courts/{id}", patch(update_court))
}
