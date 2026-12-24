use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::json;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::SentJsonBody;
use crate::modules::{access_tokens, oauth};
use crate::shared::access_token::{ACCESS_TOKEN_PREFIX, AccessTokenScope};
use crate::shared::booking::Role;
use crate::shared::messages::MSG_INVALID;
use crate::shared::oauth::OAUTH_ACCESS_TOKEN_PREFIX;

use super::protocol;
use super::tools::Caller;

const FORBIDDEN: &str = "Bạn không có quyền làm việc này";
const INVALID_TOKEN: &str = "Mã truy cập không hợp lệ";
const GENERIC: &str = "Có lỗi xảy ra. Thử lại sau";

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?.trim();
    let (scheme, rest) = value.split_once(char::is_whitespace)?;
    let token = rest.trim_start();
    (scheme.eq_ignore_ascii_case("bearer") && !token.contains(char::is_whitespace)).then_some(token)
}

fn caller(user_id: uuid::Uuid, role: Role, scope: AccessTokenScope) -> Caller {
    Caller {
        user_id,
        role,
        scope,
    }
}

async fn authenticate(state: &AppState, token: &str) -> Result<Option<Caller>, AppError> {
    let clock = state.clock.as_ref();
    if token.starts_with(ACCESS_TOKEN_PREFIX) {
        let found = access_tokens::service::authenticate(&state.db, clock, token).await?;
        return Ok(found.map(|c| caller(c.user_id, c.role, c.scope)));
    }
    if token.starts_with(OAUTH_ACCESS_TOKEN_PREFIX) {
        let found = oauth::connections::authenticate(&state.db, clock, token).await?;
        return Ok(found.map(|c| caller(c.user_id, c.role, c.scope)));
    }
    Ok(None)
}

fn message(status: StatusCode, text: &str) -> Response {
    (status, Json(json!({ "message": text }))).into_response()
}

fn unauthorized(state: &AppState) -> Response {
    let challenge = match &state.oauth.public_origin {
        Some(origin) => format!(
            r#"Bearer resource_metadata="{origin}/.well-known/oauth-protected-resource/api/mcp", scope="read book""#
        ),
        None => "Bearer".to_owned(),
    };
    let mut response = message(StatusCode::UNAUTHORIZED, INVALID_TOKEN);
    if let Ok(value) = challenge.parse() {
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, value);
    }
    response
}

async fn handle(
    State(state): State<AppState>,
    headers: HeaderMap,
    SentJsonBody(body): SentJsonBody,
) -> Response {
    if !(body.is_null() || body.is_object() || body.is_array()) {
        return AppError::bad_request(MSG_INVALID).into_response();
    }
    if headers.contains_key(header::ORIGIN) {
        return message(StatusCode::FORBIDDEN, FORBIDDEN);
    }
    let found = match bearer(&headers) {
        Some(token) => authenticate(&state, token).await,
        None => Ok(None),
    };
    match found {
        Ok(Some(caller)) => protocol::respond(&state, caller, &headers, body).await,
        Ok(None) => unauthorized(&state),
        Err(_) => message(StatusCode::INTERNAL_SERVER_ERROR, GENERIC),
    }
}

async fn not_allowed() -> Response {
    let mut response = message(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed");
    response
        .headers_mut()
        .insert(header::ALLOW, header::HeaderValue::from_static("POST"));
    response
}

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/mcp",
        post(handle).get(not_allowed).delete(not_allowed),
    )
}
