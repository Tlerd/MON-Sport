use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use super::access_token::AccessTokenScope;

pub const OAUTH_ACCESS_TOKEN_PREFIX: &str = "mot_";
pub const OAUTH_REFRESH_TOKEN_PREFIX: &str = "mor_";
pub const OAUTH_ACCESS_TTL_SECONDS: i64 = 3600;
pub const OAUTH_REFRESH_IDLE_DAYS: i64 = 30;
pub const OAUTH_CONNECTION_MAX_DAYS: i64 = 90;
pub const MAX_ACTIVE_OAUTH_CONNECTIONS: i64 = 10;
pub const OAUTH_SCOPES: [&str; 3] = ["read", "book", "offline_access"];

pub fn is_js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{0085}') || c == '\u{FEFF}'
}

pub fn scope_parts(scope: &str) -> impl Iterator<Item = &str> {
    scope.split(is_js_space).filter(|part| !part.is_empty())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedScope {
    pub access: AccessTokenScope,
    pub offline: bool,
}

pub fn parse_scope(scope: &str) -> ParsedScope {
    let has = |wanted: &str| scope_parts(scope).any(|part| part == wanted);
    ParsedScope {
        access: if has("book") {
            AccessTokenScope::Book
        } else {
            AccessTokenScope::Read
        },
        offline: has("offline_access"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthConsentView {
    pub client_name: String,
    pub client_host: String,
    pub scopes: Vec<&'static str>,
    pub data_read: [&'static str; 4],
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthDecisionResponse {
    pub redirect_to: String,
}

impl std::fmt::Debug for OAuthDecisionResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OAuthDecisionResponse")
            .field("redirect_to", &"[REDACTED]")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthConnectionView {
    pub id: Uuid,
    pub client_name: String,
    pub scope: AccessTokenScope,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OAuthConnectionList {
    pub connections: Vec<OAuthConnectionView>,
}

pub fn decision_wants_book(body: &Value) -> Option<bool> {
    let object = body.as_object()?;
    if object.keys().any(|key| key != "scopes") {
        return None;
    }
    let scopes = object.get("scopes")?.as_array()?;
    if scopes.is_empty() {
        return None;
    }
    scopes
        .iter()
        .try_fold(false, |book, scope| match scope.as_str()? {
            "read" => Some(book),
            "book" => Some(true),
            _ => None,
        })
}
