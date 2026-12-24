use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, post};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{RoleGuard, UserOwnerAdmin};
use crate::shared::convert::path_uuid;
use crate::shared::notification::{
    NotificationReadAllResponse, NotificationReadResponse, NotificationsListResponse,
};

use super::service;

pub async fn list(
    RoleGuard(user, _): RoleGuard<UserOwnerAdmin>,
    State(state): State<AppState>,
) -> Result<Json<NotificationsListResponse>, AppError> {
    Ok(Json(service::list_for_user(&state.db, user.id).await?))
}

pub async fn read_all(
    RoleGuard(user, _): RoleGuard<UserOwnerAdmin>,
    State(state): State<AppState>,
) -> Result<Json<NotificationReadAllResponse>, AppError> {
    Ok(Json(
        service::mark_all_as_read(&state.db, state.clock.as_ref(), user.id).await?,
    ))
}

pub async fn read_one(
    RoleGuard(user, _): RoleGuard<UserOwnerAdmin>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<NotificationReadResponse>, AppError> {
    let id = path_uuid(&raw_id)?;
    Ok(Json(
        service::mark_as_read(&state.db, state.clock.as_ref(), user.id, id).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/notifications", get(list))
        .route("/api/notifications/read-all", post(read_all))
        .route("/api/notifications/{id}/read", post(read_one))
}
