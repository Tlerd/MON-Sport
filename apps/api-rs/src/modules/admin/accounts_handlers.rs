use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{AdminOnly, JsonBody, RoleGuard, SentJsonBody};
use crate::shared::account_input::{validate_create_owner, validate_user_search};
use crate::shared::admin_views::AccountView;
use crate::shared::booking::Role;
use crate::shared::convert::{instant_ms, path_uuid};
use crate::shared::messages::MSG_ADMIN_NOT_LOCKABLE;

use super::{accounts_db, stats_handlers};

pub async fn create_owner(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    SentJsonBody(body): SentJsonBody,
) -> Result<(StatusCode, Json<AccountView>), AppError> {
    let input = validate_create_owner(&body).map_err(AppError::bad_request)?;
    let now_ms = instant_ms(state.clock.now())?;
    let view = accounts_db::create_owner(&state, &input, now_ms, Uuid::now_v7()).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn owners(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
) -> Result<Json<Vec<AccountView>>, AppError> {
    Ok(Json(accounts_db::list_owners(&state.db).await?))
}

pub async fn find(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    JsonBody(body): JsonBody,
) -> Result<Json<Vec<AccountView>>, AppError> {
    let phone = validate_user_search(&body).map_err(AppError::bad_request)?;
    Ok(Json(accounts_db::find_by_phone(&state.db, &phone).await?))
}

pub async fn lock(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<AccountView>, AppError> {
    let id = path_uuid(&raw_id)?.to_string();
    let now_ms = instant_ms(state.clock.now())?;
    accounts_db::lock_account(&state.db, &id, now_ms).await?;
    let user = accounts_db::load_account(&state.db, &id).await?;
    if user.role == Role::Admin {
        return Err(AppError::bad_request(MSG_ADMIN_NOT_LOCKABLE));
    }
    Ok(Json(user.account_view()?))
}

pub async fn unlock(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<AccountView>, AppError> {
    let id = path_uuid(&raw_id)?.to_string();
    let now_ms = instant_ms(state.clock.now())?;
    accounts_db::unlock_account(&state.db, &id, now_ms).await?;
    let user = accounts_db::load_account(&state.db, &id).await?;
    Ok(Json(user.account_view()?))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/admin/owners", get(owners).post(create_owner))
        .route("/api/admin/users/search", post(find))
        .route("/api/admin/users/{id}/lock", post(lock))
        .route("/api/admin/users/{id}/unlock", post(unlock))
        .route("/api/admin/stats", get(stats_handlers::get_stats))
}
