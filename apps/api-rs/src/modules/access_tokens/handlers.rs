use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::routing::{delete, get};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{JsonBody, RoleGuard, UserOnly};
use crate::shared::access_token::{
    AccessTokenList, CreateAccessTokenResponse, validate_create_access_token,
};

use super::service;

pub async fn list(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
) -> Result<Json<AccessTokenList>, AppError> {
    let tokens = service::list(&state.db, state.clock.as_ref(), user.id).await?;
    Ok(Json(AccessTokenList { tokens }))
}

pub async fn create(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, HeaderMap, Json<CreateAccessTokenResponse>), AppError> {
    let input = validate_create_access_token(&body).map_err(AppError::bad_request)?;
    let created = service::create(&state.db, state.clock.as_ref(), user.id, &input).await?;
    let mut headers = HeaderMap::new();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok((StatusCode::CREATED, headers, Json(created)))
}

pub async fn revoke(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<StatusCode, AppError> {
    service::revoke(&state.db, state.clock.as_ref(), user.id, &raw_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/me/access-tokens", get(list).post(create))
        .route("/api/me/access-tokens/{id}", delete(revoke))
}
