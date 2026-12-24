use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{Path, RawQuery, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::json;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{
    ClientIp, RoleGuard, SentJsonBody, ThrottleCounter, ThrottleService, UserOnly, ip_bucket,
};
use crate::shared::messages::{MSG_FORBIDDEN, MSG_INVALID, MSG_TOO_MANY_COMMANDS};
use crate::shared::oauth::{
    OAUTH_SCOPES, OAuthConnectionList, OAuthConsentView, OAuthDecisionResponse, decision_wants_book,
};

use super::authorize::{self, AuthorizeResult};
use super::connections;
use super::form::read_form;
use super::service;
use super::token::{self, TokenError};

const METADATA_CACHE: &str = "public, max-age=3600";

const ERROR_PAGE: &str = r#"<!doctype html>
<html lang="vi">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>MONSPORT</title></head>
<body style="font-family:system-ui,sans-serif;max-width:32rem;margin:4rem auto;padding:0 1rem">
<h1>Ứng dụng này không nối được với MONSPORT</h1>
<p>Quay lại ứng dụng và thử nối lại. Nếu lỗi vẫn còn, hãy báo cho người đã đưa bạn đường dẫn này.</p>
</body>
</html>"#;

fn require_origin(state: &AppState) -> Result<&str, AppError> {
    state
        .oauth
        .public_origin
        .as_deref()
        .ok_or_else(|| AppError::Http {
            status: StatusCode::NOT_FOUND,
            body: json!({ "statusCode": 404, "message": "Not Found" }),
        })
}

fn assert_origin(state: &AppState, headers: &HeaderMap) -> Result<(), AppError> {
    let mut origins = headers.get_all(header::ORIGIN).iter();
    let Some(origin) = origins.next() else {
        return Ok(());
    };
    if origins.next().is_some() || origin.as_bytes() != require_origin(state)?.as_bytes() {
        return Err(AppError::forbidden(MSG_FORBIDDEN));
    }
    Ok(())
}

async fn throttle(
    state: &AppState,
    counter: ThrottleCounter,
    ip: Option<&str>,
) -> Result<(), AppError> {
    let service = ThrottleService::new(&state.db, state.clock.as_ref(), &state.auth.session_secret);
    let refused = service.hit(counter, &ip_bucket(ip)).await?;
    service.cleanup_old().await?;
    match refused {
        Some(_) => Err(AppError::message(
            StatusCode::TOO_MANY_REQUESTS,
            MSG_TOO_MANY_COMMANDS,
        )),
        None => Ok(()),
    }
}

async fn authorize(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    RawQuery(query): RawQuery,
) -> Result<Response, AppError> {
    let origin = require_origin(&state)?;
    throttle(&state, ThrottleCounter::OAuthAuthorizeIp, ip.as_deref()).await?;
    let result = authorize::start_authorization(
        &state.db,
        state.clock.as_ref(),
        &state.oauth.fetcher,
        origin,
        query.as_deref(),
    )
    .await?;
    Ok(match result {
        AuthorizeResult::Redirect(target) => {
            let location = HeaderValue::from_str(&target).map_err(|_| {
                AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
            })?;
            (StatusCode::FOUND, [(header::LOCATION, location)]).into_response()
        }
        AuthorizeResult::ClientError => (
            StatusCode::BAD_REQUEST,
            [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
            ERROR_PAGE,
        )
            .into_response(),
    })
}

fn grant_error(code: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": code }))).into_response()
}

async fn token_grant(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    body: Result<Bytes, BytesRejection>,
) -> Result<Response, AppError> {
    let form = read_form(&headers, body)?;
    let origin = require_origin(&state)?;
    throttle(&state, ThrottleCounter::OAuthTokenIp, ip.as_deref()).await?;
    let reply = match form {
        None => grant_error("invalid_request"),
        Some(form) => match token::issue(&state.db, state.clock.as_ref(), origin, &form).await {
            Ok(tokens) => Json(tokens).into_response(),
            Err(TokenError::Grant(code)) => grant_error(code),
            Err(TokenError::Failed(error)) => error.into_response(),
        },
    };
    let no_store = [
        (header::CACHE_CONTROL, "no-store"),
        (header::PRAGMA, "no-cache"),
    ];
    Ok((no_store, reply).into_response())
}

async fn consent(
    RoleGuard(_, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<OAuthConsentView>, AppError> {
    require_origin(&state)?;
    Ok(Json(
        service::consent(&state.db, state.clock.as_ref(), &id).await?,
    ))
}

async fn approve(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    SentJsonBody(body): SentJsonBody,
) -> Result<Json<OAuthDecisionResponse>, AppError> {
    assert_origin(&state, &headers)?;
    let wants_book =
        decision_wants_book(&body).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let origin = require_origin(&state)?;
    let decision = service::approve(
        &state.db,
        state.clock.as_ref(),
        origin,
        user.id,
        &id,
        wants_book,
    )
    .await?;
    Ok(Json(decision))
}

async fn deny(
    RoleGuard(_, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<OAuthDecisionResponse>, AppError> {
    assert_origin(&state, &headers)?;
    let origin = require_origin(&state)?;
    Ok(Json(
        service::deny(&state.db, state.clock.as_ref(), origin, &id).await?,
    ))
}

async fn list_connections(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
) -> Result<Json<OAuthConnectionList>, AppError> {
    let connections = connections::list(&state.db, state.clock.as_ref(), user.id).await?;
    Ok(Json(OAuthConnectionList { connections }))
}

async fn revoke_connection(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    connections::revoke(&state.db, state.clock.as_ref(), user.id, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn protected_resource(State(state): State<AppState>) -> Result<Response, AppError> {
    let origin = require_origin(&state)?;
    let body = json!({
        "resource": format!("{origin}/api/mcp"),
        "authorization_servers": [origin],
        "scopes_supported": OAUTH_SCOPES,
        "bearer_methods_supported": ["header"],
    });
    Ok(([(header::CACHE_CONTROL, METADATA_CACHE)], Json(body)).into_response())
}

async fn authorization_server(State(state): State<AppState>) -> Result<Response, AppError> {
    let origin = require_origin(&state)?;
    let body = json!({
        "issuer": origin,
        "authorization_endpoint": format!("{origin}/api/oauth/authorize"),
        "token_endpoint": format!("{origin}/api/oauth/token"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "client_id_metadata_document_supported": true,
        "scopes_supported": OAUTH_SCOPES,
        "authorization_response_iss_parameter_supported": true,
    });
    Ok(([(header::CACHE_CONTROL, METADATA_CACHE)], Json(body)).into_response())
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/.well-known/oauth-protected-resource/api/mcp",
            get(protected_resource),
        )
        .route(
            "/.well-known/oauth-authorization-server",
            get(authorization_server),
        )
        .route("/api/oauth/authorize", get(authorize))
        .route("/api/oauth/token", post(token_grant))
        .route("/api/oauth/requests/{id}", get(consent))
        .route("/api/oauth/requests/{id}/approve", post(approve))
        .route("/api/oauth/requests/{id}/deny", post(deny))
        .route("/api/me/oauth-connections", get(list_connections))
        .route("/api/me/oauth-connections/{id}", delete(revoke_connection))
}
