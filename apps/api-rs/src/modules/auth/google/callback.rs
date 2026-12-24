use axum::extract::State;
use axum::http::{HeaderMap, Uri};
use axum::response::Response;
use url::Url;
use uuid::Uuid;

use super::cookies::{self, FlowMode, FlowPayload, PendingPayload, VerifyPayload};
use super::provider::{Provider, Setup};
use super::store::{self, Account};
use super::token::{Grant, Identity};
use super::{Enabled, internal, now_ms, otp_required, redirect, session_cookie};
use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::session::{SESSION_COOKIE, cookie_value_from_headers, read_session};
use crate::modules::auth::{AuthEventKind, ClientMeta, is_session_revoked, record_auth_event};
use crate::modules::database::is_unique_violation;

const KNOWN_ERRORS: [&str; 7] = [
    "access_denied",
    "state",
    "token",
    "taken",
    "session",
    "locked",
    "config",
];

struct Outcome {
    location: String,
    cookie: Option<String>,
    session_user: Option<String>,
}

impl Outcome {
    fn to(location: &str) -> Self {
        Self {
            location: location.to_owned(),
            cookie: None,
            session_user: None,
        }
    }

    fn error(code: &str) -> Self {
        let code = KNOWN_ERRORS
            .into_iter()
            .find(|known| *known == code)
            .unwrap_or("unknown");
        Self::to(&format!("/?google_error={code}"))
    }
}

struct Query(Vec<(String, String)>);

impl Query {
    fn parse(raw: &str) -> Self {
        Self(
            url::form_urlencoded::parse(raw.as_bytes())
                .into_owned()
                .collect(),
        )
    }

    fn all(&self, name: &str) -> Vec<&str> {
        let matches = self.0.iter().filter(|(key, _)| key == name);
        matches.map(|(_, value)| value.as_str()).collect()
    }

    fn single(&self, name: &str) -> Result<Option<&str>, ()> {
        match self.all(name).as_slice() {
            [] => Ok(None),
            [value] => Ok(Some(value)),
            _ => Err(()),
        }
    }

    fn sent_error(&self) -> Option<String> {
        let values = self.all("error");
        match values.as_slice() {
            [] | [""] => None,
            _ => Some(values.join(",")),
        }
    }

    fn is_valid_response(&self, provider: &Provider) -> bool {
        let absent = |name: &str| matches!(self.single(name), Ok(None));
        let blank = |name: &str| matches!(self.single(name), Ok(None | Some("")));
        let issuer_ok = match self.single("iss") {
            Ok(None | Some("")) => provider.authorization_response_iss_parameter_supported != true,
            Ok(Some(issuer)) => issuer == provider.issuer,
            Err(()) => false,
        };
        issuer_ok && blank("response") && blank("error") && absent("id_token") && absent("token")
    }
}

pub(super) async fn callback(
    Enabled(setup): Enabled,
    State(state): State<AppState>,
    meta: ClientMeta,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let query = Query::parse(uri.query().unwrap_or_default());
    let outcome = match query.sent_error() {
        Some(error) => Outcome::error(&error),
        None => resolve(&state, &setup, uri.path(), &headers, &query).await?,
    };
    let mut set = vec![cookies::clear::<FlowPayload>()];
    set.extend(outcome.cookie);
    if let Some(user_id) = outcome.session_user {
        if let Ok(uuid) = Uuid::parse_str(&user_id)
            && let Err(err) = record_auth_event(
                &state.db,
                uuid,
                AuthEventKind::Login,
                state.clock.now(),
                &meta,
            )
            .await
        {
            eprintln!("AuthEvent google login insert failed: {err:?}");
        }
        set.push(session_cookie(&state, &user_id)?);
    }
    redirect(&outcome.location, &set)
}

fn redirect_uri(configured: &str, path: &str) -> Option<String> {
    let mut url = Url::parse(configured).ok()?.join(path).ok()?;
    url.set_query(None);
    url.set_fragment(None);
    Some(url.into())
}

async fn resolve(
    state: &AppState,
    setup: &Setup,
    path: &str,
    headers: &HeaderMap,
    query: &Query,
) -> Result<Outcome, AppError> {
    let secret = &state.auth.session_secret;
    let flow = cookies::read::<FlowPayload>(secret, headers, now_ms(state)?);
    let Some(flow) = flow.filter(|flow| query.single("state") == Ok(Some(flow.state.as_str())))
    else {
        return Ok(Outcome::error("state"));
    };
    let Ok(Some(code)) = query.single("code") else {
        return Ok(Outcome::error("token"));
    };
    if code.is_empty() {
        return Ok(Outcome::error("token"));
    }
    let Some(provider) = setup.provider().await else {
        return Ok(Outcome::error("config"));
    };
    let redirect_uri = redirect_uri(&setup.config.redirect_uri, path);
    let (true, Some(redirect_uri)) = (query.is_valid_response(&provider), redirect_uri) else {
        return Ok(Outcome::error("token"));
    };
    let grant = Grant {
        config: &setup.config,
        provider: &provider,
        code,
        code_verifier: &flow.code_verifier,
        redirect_uri: &redirect_uri,
        nonce: &flow.nonce,
    };
    let Some(identity) = grant.redeem().await else {
        return Ok(Outcome::error("token"));
    };
    let landed = match flow.mode {
        FlowMode::Login => login(state, identity).await,
        FlowMode::Link => link(state, headers, flow.user_id.as_deref(), &identity.sub).await,
    };
    Ok(landed.unwrap_or_else(|error| {
        if let AppError::Db(cause) = error {
            eprintln!("Google callback failed: {cause}");
        }
        Outcome::error("unknown")
    }))
}

async fn login(state: &AppState, identity: Identity) -> Result<Outcome, AppError> {
    let secret = &state.auth.session_secret;
    let secure = state.auth.secure_cookies;
    let now = now_ms(state)?;
    let Some(account) = Account::by_sub(&state.db, &identity.sub).await? else {
        let pending = PendingPayload {
            sub: identity.sub,
            email: identity.email,
            name: identity.name,
        };
        let cookie = cookies::set(secret, &pending, now, secure).ok_or_else(internal)?;
        return Ok(Outcome {
            cookie: Some(cookie),
            ..Outcome::to("/?google=complete")
        });
    };
    if account.locked || account.deleted {
        return Ok(Outcome::error("locked"));
    }
    if account.verified || !otp_required(state) {
        return Ok(Outcome {
            session_user: Some(account.id),
            ..Outcome::to("/")
        });
    }
    let verify = VerifyPayload {
        user_id: account.id,
        sub: identity.sub,
    };
    let cookie = cookies::set(secret, &verify, now, secure).ok_or_else(internal)?;
    Ok(Outcome {
        cookie: Some(cookie),
        ..Outcome::to("/?google=verify")
    })
}

async fn link(
    state: &AppState,
    headers: &HeaderMap,
    flow_user: Option<&str>,
    sub: &str,
) -> Result<Outcome, AppError> {
    let cookie = cookie_value_from_headers(headers, SESSION_COOKIE);
    let session = read_session(
        &state.auth.session_secret,
        cookie.as_deref(),
        now_ms(state)?,
    );
    let (session, user_id) = match (session, flow_user) {
        (Some(session), Some(user_id)) if session.user_id == user_id => (session, user_id),
        _ => return Ok(Outcome::error("session")),
    };
    let account = Account::by_id(&state.db, user_id).await?;
    let Some(account) = account.filter(|account| !account.locked && !account.deleted) else {
        return Ok(Outcome::error("locked"));
    };
    if is_session_revoked(account.sessions_valid_from_ms, session.issued_at_ms) {
        return Ok(Outcome::error("session"));
    }
    if account.google_sub.is_some() {
        return Ok(Outcome::error("taken"));
    }
    let other = Account::by_sub(&state.db, sub).await?;
    if other.is_some_and(|other| other.id != user_id) {
        return Ok(Outcome::error("taken"));
    }
    match store::link(&state.db, user_id, sub).await {
        Ok(true) => Ok(Outcome::to("/")),
        Ok(false) => Ok(Outcome::error("taken")),
        Err(error) if is_unique_violation(&error) => Ok(Outcome::error("taken")),
        Err(error) => Err(AppError::Db(error)),
    }
}
