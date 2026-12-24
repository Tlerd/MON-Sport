use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{RoleGuard, SentJsonBody, UserOwnerAdmin};
use crate::shared::messages::{MSG_INVALID, MSG_PUSH_OFF};
use crate::shared::push::{
    PushPublicKeyResponse, refused_host, validate_push_subscribe, validate_push_unsubscribe,
};

use super::subscriptions;

fn public_key_of(state: &AppState) -> Result<String, AppError> {
    state
        .vapid
        .as_ref()
        .map(|vapid| vapid.public_key.clone())
        .ok_or_else(|| AppError::not_found(MSG_PUSH_OFF))
}

async fn public_key(
    RoleGuard(_, _): RoleGuard<UserOwnerAdmin>,
    State(state): State<AppState>,
) -> Result<Json<PushPublicKeyResponse>, AppError> {
    Ok(Json(PushPublicKeyResponse {
        public_key: public_key_of(&state)?,
    }))
}

async fn subscribe(
    RoleGuard(user, _): RoleGuard<UserOwnerAdmin>,
    State(state): State<AppState>,
    SentJsonBody(body): SentJsonBody,
) -> Result<StatusCode, AppError> {
    public_key_of(&state)?;
    let Some(input) = validate_push_subscribe(&body) else {
        if let Some(host) = refused_host(&body) {
            eprintln!("Push endpoint refused (host {host})");
        }
        return Err(AppError::bad_request(MSG_INVALID));
    };
    let created =
        subscriptions::subscribe(&state.db, state.clock.as_ref(), user.id, &input).await?;
    Ok(if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    })
}

async fn unsubscribe(
    RoleGuard(user, _): RoleGuard<UserOwnerAdmin>,
    State(state): State<AppState>,
    SentJsonBody(body): SentJsonBody,
) -> Result<StatusCode, AppError> {
    let endpoint =
        validate_push_unsubscribe(&body).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    subscriptions::unsubscribe(&state.db, user.id, &endpoint).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/push/public-key", get(public_key))
        .route(
            "/api/push/subscriptions",
            post(subscribe).delete(unsubscribe),
        )
}
