use axum::Json;
use axum::Router;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{RoleGuard, SentJsonBody, UserOnly};
use crate::shared::convert::path_uuid;
use crate::shared::match_input::{parse_lobby_query, validate_create_match, validate_rating};
use crate::shared::match_views::{MatchDetailView, MatchRequestView, MatchView, PlayerRatingView};
use crate::shared::messages::MSG_INVALID;

use super::requests::Decision;
use super::{lifecycle, moves, ratings, requests, service, stream};

type User = RoleGuard<UserOnly>;
type Reply<T> = Result<Json<T>, AppError>;

async fn list(
    State(state): State<AppState>,
    query: Result<Query<Vec<(String, String)>>, QueryRejection>,
) -> Reply<Vec<MatchView>> {
    let invalid = || AppError::bad_request(MSG_INVALID);
    let Query(pairs) = query.map_err(|_| invalid())?;
    let query = parse_lobby_query(&pairs).ok_or_else(invalid)?;
    Ok(Json(service::list(&state, &query).await?))
}

async fn joined(RoleGuard(user, _): User, State(state): State<AppState>) -> Reply<Vec<MatchView>> {
    Ok(Json(service::joined(&state, user.id).await?))
}

async fn detail(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Reply<MatchDetailView> {
    Ok(Json(
        service::detail(&state, user.id, path_uuid(&id)?).await?,
    ))
}

async fn list_requests(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Reply<Vec<MatchRequestView>> {
    Ok(Json(
        requests::list(&state, user.id, path_uuid(&id)?).await?,
    ))
}

async fn list_ratings(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Reply<Vec<PlayerRatingView>> {
    Ok(Json(ratings::list(&state, user.id, path_uuid(&id)?).await?))
}

async fn rate(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path((id, player)): Path<(String, String)>,
    SentJsonBody(body): SentJsonBody,
) -> Reply<PlayerRatingView> {
    let (id, player) = (path_uuid(&id)?, path_uuid(&player)?);
    let rating = validate_rating(&body).map_err(AppError::bad_request)?;
    Ok(Json(
        ratings::rate(&state, user.id, id, player, rating).await?,
    ))
}

async fn create(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    SentJsonBody(body): SentJsonBody,
) -> Result<(StatusCode, Json<MatchView>), AppError> {
    let input = validate_create_match(&body).map_err(AppError::bad_request)?;
    let view = lifecycle::create(&state, user.id, &input).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

async fn join(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Reply<MatchDetailView> {
    Ok(Json(moves::join(&state, user.id, path_uuid(&id)?).await?))
}

async fn leave(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Reply<MatchDetailView> {
    Ok(Json(moves::leave(&state, user.id, path_uuid(&id)?).await?))
}

async fn decide(
    state: &AppState,
    host: uuid::Uuid,
    id: &str,
    player: &str,
    decision: Decision,
) -> Reply<MatchDetailView> {
    let (id, player) = (path_uuid(id)?, path_uuid(player)?);
    Ok(Json(
        requests::decide(state, host, id, player, decision).await?,
    ))
}

async fn approve(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path((id, player)): Path<(String, String)>,
) -> Reply<MatchDetailView> {
    decide(&state, user.id, &id, &player, Decision::Approve).await
}

async fn reject(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path((id, player)): Path<(String, String)>,
) -> Reply<MatchDetailView> {
    decide(&state, user.id, &id, &player, Decision::Reject).await
}

async fn cancel(
    RoleGuard(user, _): User,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Reply<MatchView> {
    Ok(Json(
        lifecycle::cancel(&state, user.id, path_uuid(&id)?).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/matches", get(list).post(create))
        .route("/api/matches/joined", get(joined))
        .route("/api/matches/stream", get(stream::stream))
        .route("/api/matches/{id}", get(detail))
        .route("/api/matches/{id}/requests", get(list_requests))
        .route("/api/matches/{id}/ratings", get(list_ratings))
        .route("/api/matches/{id}/ratings/{user_id}", put(rate))
        .route("/api/matches/{id}/join", post(join))
        .route("/api/matches/{id}/leave", post(leave))
        .route(
            "/api/matches/{id}/requests/{user_id}/approve",
            post(approve),
        )
        .route("/api/matches/{id}/requests/{user_id}/reject", post(reject))
        .route("/api/matches/{id}/cancel", post(cancel))
}
