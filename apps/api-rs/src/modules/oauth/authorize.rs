use sqlx::PgPool;
use url::Url;
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::convert::instant_ms;
use crate::shared::oauth::{OAUTH_SCOPES, is_js_space, scope_parts};

use super::fetcher::ClientMetadataFetcher;
use super::form::query_fields;
use super::helpers::{DAY_MS, MAX_URL, REQUEST_TTL_MS, js_length, redirect_url};

const MAX_SCOPE: usize = 100;
const MAX_STATE: usize = 500;

#[derive(PartialEq, Eq)]
pub enum AuthorizeResult {
    Redirect(String),
    ClientError,
}

struct Accepted<'a> {
    client_id: &'a str,
    client_name: String,
    redirect_uri: &'a str,
    challenge: &'a str,
    scope: &'a str,
    state: Option<&'a str>,
    resource: &'a str,
}

fn is_safe_redirect(uri: &str) -> bool {
    let Ok(url) = Url::parse(uri) else {
        return false;
    };
    let loopback = url.scheme() == "http"
        && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    url.fragment().is_none_or(str::is_empty) && (url.scheme() == "https" || loopback)
}

fn is_challenge(value: &str) -> bool {
    value.len() == 43
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub async fn start_authorization(
    pool: &PgPool,
    clock: &dyn Clock,
    fetcher: &ClientMetadataFetcher,
    origin: &str,
    query: Option<&str>,
) -> Result<AuthorizeResult, AppError> {
    let fail = Ok(AuthorizeResult::ClientError);
    let Some(params) = query_fields(query) else {
        return fail;
    };
    let get = |name: &str| params.get(name).map(String::as_str);
    let fits = |value: &&str| !value.is_empty() && js_length(value) <= MAX_URL;
    let (Some(client_id), Some(redirect_uri)) = (
        get("client_id").filter(fits),
        get("redirect_uri").filter(fits),
    ) else {
        return fail;
    };
    let Some(client) = fetcher.fetch(client_id).await else {
        return fail;
    };
    if !client.redirect_uris.iter().any(|uri| uri == redirect_uri)
        || !is_safe_redirect(redirect_uri)
    {
        return fail;
    }

    let state = get("state");
    let challenge = get("code_challenge").unwrap_or("");
    let asked = get("scope").unwrap_or("").trim_matches(is_js_space);
    let scope = if asked.is_empty() { "read" } else { asked };
    let resource = format!("{origin}/api/mcp");
    let unknown_scope = js_length(scope) > MAX_SCOPE
        || !scope_parts(scope).all(|part| OAUTH_SCOPES.contains(&part));
    let bad_state = state.is_some_and(|state| {
        js_length(state) > MAX_STATE || state.chars().any(|c| c.is_ascii_control())
    });
    let error = if get("response_type") != Some("code") {
        Some("unsupported_response_type")
    } else if get("code_challenge_method") != Some("S256") || !is_challenge(challenge) {
        Some("invalid_request")
    } else if get("resource") != Some(resource.as_str()) {
        Some("invalid_target")
    } else if unknown_scope {
        Some("invalid_scope")
    } else if bad_state {
        Some("invalid_request")
    } else {
        None
    };
    if let Some(error) = error {
        let params = [
            ("error", Some(error)),
            ("state", state),
            ("iss", Some(origin)),
        ];
        return Ok(redirect_url(redirect_uri, &params)
            .map_or(AuthorizeResult::ClientError, AuthorizeResult::Redirect));
    }

    let accepted = Accepted {
        client_id,
        client_name: client.client_name,
        redirect_uri,
        challenge,
        scope,
        state,
        resource: &resource,
    };
    let id = store_request(pool, instant_ms(clock.now())?, &accepted).await?;
    Ok(AuthorizeResult::Redirect(format!(
        "{origin}/ket-noi-ai/cho-phep?yeu-cau={id}"
    )))
}

async fn store_request(
    pool: &PgPool,
    now_ms: i64,
    request: &Accepted<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query(
        r#"DELETE FROM "OAuthRequest" WHERE "expiresAt" < to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)"#,
    )
    .bind(now_ms - DAY_MS)
    .execute(pool)
    .await?;
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "OAuthRequest" (id, "clientId", "clientName", "redirectUri", "codeChallenge", scope, state, resource, "expiresAt", "createdAt")
           VALUES ($1::text::uuid, $2, $3, $4, $5, $6, $7, $8,
                   to_timestamp($9::bigint::double precision / 1000)::timestamptz(3),
                   to_timestamp($10::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(id.to_string())
    .bind(request.client_id)
    .bind(&request.client_name)
    .bind(request.redirect_uri)
    .bind(request.challenge)
    .bind(request.scope)
    .bind(request.state)
    .bind(request.resource)
    .bind(now_ms + REQUEST_TTL_MS)
    .bind(now_ms)
    .execute(pool)
    .await?;
    Ok(id)
}
