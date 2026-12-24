use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use rand::rngs::OsRng;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use url::Url;

use super::cookies::{self, FlowMode, FlowPayload};
use super::provider::{Provider, Setup};
use super::store::{self, Account};
use super::{Enabled, internal, now_ms, redirect, set_cookies};
use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{AuthUser, ClientIp, JsonBody, ThrottleService};
use crate::shared::google_auth::link_password;
use crate::shared::messages::{
    MSG_ACCOUNT_LOCKED, MSG_BAD_CREDENTIALS, MSG_SET_PASSWORD_FIRST, MSG_TOO_MANY_ATTEMPTS,
};

struct Started {
    url: String,
    cookie: String,
}

fn random_token() -> String {
    let mut bytes = [0_u8; 32];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn begin(
    state: &AppState,
    setup: &Setup,
    provider: &Provider,
    mode: FlowMode,
    user_id: Option<String>,
) -> Result<Started, AppError> {
    let flow = FlowPayload {
        state: random_token(),
        nonce: random_token(),
        code_verifier: random_token(),
        mode,
        user_id,
    };
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(flow.code_verifier.as_bytes()));
    let mut url = Url::parse(&provider.authorization_endpoint).map_err(|_| internal())?;
    url.query_pairs_mut()
        .append_pair("redirect_uri", &setup.config.redirect_uri)
        .append_pair("scope", "openid email profile")
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &flow.state)
        .append_pair("nonce", &flow.nonce)
        .append_pair("client_id", &setup.config.client_id)
        .append_pair("response_type", "code");
    let cookie = cookies::set(
        &state.auth.session_secret,
        &flow,
        now_ms(state)?,
        state.auth.secure_cookies,
    )
    .ok_or_else(internal)?;
    Ok(Started {
        url: url.into(),
        cookie,
    })
}

pub(super) async fn start(
    Enabled(setup): Enabled,
    State(state): State<AppState>,
) -> Result<Response, AppError> {
    let Some(provider) = setup.provider().await else {
        return redirect("/?google_error=config", &[]);
    };
    let started = begin(&state, &setup, &provider, FlowMode::Login, None)?;
    redirect(&started.url, &[started.cookie])
}

async fn own_account(state: &AppState, user: &AuthUser) -> Result<Account, AppError> {
    let account = Account::by_id(&state.db, &user.id.to_string())
        .await?
        .filter(|account| !account.deleted)
        .ok_or_else(|| AppError::plain(StatusCode::UNAUTHORIZED, "Unauthorized"))?;
    if account.locked {
        return Err(AppError::forbidden(MSG_ACCOUNT_LOCKED));
    }
    Ok(account)
}

pub(super) async fn link_start(
    Enabled(setup): Enabled,
    user: AuthUser,
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    JsonBody(body): JsonBody,
) -> Result<(HeaderMap, Json<Value>), AppError> {
    let provider = setup
        .provider()
        .await
        .ok_or_else(|| AppError::plain(StatusCode::SERVICE_UNAVAILABLE, "Service Unavailable"))?;
    let account = own_account(&state, &user).await?;
    let throttle =
        ThrottleService::new(&state.db, state.clock.as_ref(), &state.auth.session_secret);
    if let Some(retry_after) = throttle
        .consume_login(&account.phone, ip.as_deref())
        .await?
    {
        return Err(AppError::too_many_requests(
            retry_after,
            MSG_TOO_MANY_ATTEMPTS,
        ));
    }
    let wrong = || AppError::unauthorized(MSG_BAD_CREDENTIALS);
    let password = link_password(&body).ok_or_else(wrong)?;
    let matched = state
        .auth
        .passwords
        .verify_or_dummy(account.password_hash.as_deref(), password)
        .await?;
    if !matched {
        return Err(wrong());
    }
    throttle.login_succeeded(&account.phone).await?;
    let started = begin(&state, &setup, &provider, FlowMode::Link, Some(account.id))?;
    Ok((
        set_cookies(&[started.cookie])?,
        Json(json!({ "url": started.url })),
    ))
}

pub(super) async fn unlink(
    Enabled(_): Enabled,
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let account = own_account(&state, &user).await?;
    if account.password_hash.as_deref().is_none_or(str::is_empty) {
        return Err(AppError::bad_request(MSG_SET_PASSWORD_FIRST));
    }
    store::unlink(&state.db, &account.id).await?;
    Ok(Json(json!({ "ok": true })))
}
