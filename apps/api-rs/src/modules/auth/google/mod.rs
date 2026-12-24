mod callback;
mod config;
mod cookies;
mod provider;
mod signup;
mod start;
mod store;
mod token;

use axum::Router;
use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::routing::{get, post};
use axum::{Json, response::IntoResponse};
use serde_json::json;
use std::sync::Arc;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::session::format_session_cookie;
use crate::modules::auth::session::issue_session;
use crate::modules::otp::OtpProvider;
use crate::shared::booking_time::to_unix_ms;

pub use config::GoogleConfig;
#[cfg(feature = "test-hooks")]
pub use provider::TestSetup;
#[cfg(feature = "test-hooks")]
pub async fn test_link_user(pool: &sqlx::PgPool, id: &str, sub: &str) -> Result<bool, sqlx::Error> {
    store::link(pool, id, sub).await
}
pub use provider::{GoogleState, Provider};

use provider::Setup;

struct Enabled(Arc<Setup>);

impl FromRequestParts<AppState> for Enabled {
    type Rejection = AppError;

    async fn from_request_parts(
        _parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let setup = state.google.setup();
        if !setup.config.enabled {
            return Err(AppError::plain(StatusCode::NOT_FOUND, "Not Found"));
        }
        Ok(Self(setup))
    }
}

pub(super) fn otp_required(state: &AppState) -> bool {
    match state.otp.config().provider {
        OtpProvider::Unset => false,
        OtpProvider::Esms(_) | OtpProvider::Dev | OtpProvider::Unknown => true,
    }
}

struct OtpEnabled;

impl FromRequestParts<AppState> for OtpEnabled {
    type Rejection = AppError;

    async fn from_request_parts(
        _parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if !otp_required(state) {
            return Err(AppError::plain(StatusCode::NOT_FOUND, "Not Found"));
        }
        Ok(Self)
    }
}

fn internal() -> AppError {
    AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
}

fn now_ms(state: &AppState) -> Result<i64, AppError> {
    i64::try_from(to_unix_ms(state.clock.now())).map_err(|_| internal())
}

fn header_pair(name: HeaderName, value: &str) -> Result<(HeaderName, HeaderValue), AppError> {
    let value = HeaderValue::from_str(value).map_err(|_| internal())?;
    Ok((name, value))
}

fn set_cookies(cookies: &[String]) -> Result<HeaderMap, AppError> {
    let mut headers = HeaderMap::new();
    for cookie in cookies {
        let (name, value) = header_pair(header::SET_COOKIE, cookie)?;
        headers.append(name, value);
    }
    Ok(headers)
}

fn redirect(location: &str, cookies: &[String]) -> Result<axum::response::Response, AppError> {
    let mut headers = set_cookies(cookies)?;
    let (name, value) = header_pair(header::LOCATION, location)?;
    headers.insert(name, value);
    Ok((StatusCode::FOUND, headers).into_response())
}

fn session_cookie(state: &AppState, user_id: &str) -> Result<String, AppError> {
    let now_ms = now_ms(state)?;
    let token = issue_session(&state.auth.session_secret, user_id, now_ms).ok_or_else(internal)?;
    Ok(format_session_cookie(
        &token,
        now_ms,
        state.auth.secure_cookies,
    ))
}

async fn providers(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({ "google": state.google.setup().config.enabled }))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/providers", get(providers))
        .route("/api/auth/google/start", get(start::start))
        .route("/api/auth/google/link-start", post(start::link_start))
        .route("/api/auth/google/callback", get(callback::callback))
        .route("/api/auth/google/pending", get(signup::pending))
        .route("/api/auth/google/otp", post(signup::otp))
        .route("/api/auth/google/complete", post(signup::complete))
        .route("/api/auth/google/verify", post(signup::verify))
        .route("/api/auth/google/unlink", post(start::unlink))
}
