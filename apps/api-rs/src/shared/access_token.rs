use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use super::account::js_trim;
use super::account_input::as_object;
use super::messages::MSG_INVALID;

pub const ACCESS_TOKEN_PREFIX: &str = "mst_";
pub const MAX_ACTIVE_ACCESS_TOKENS: i64 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "AccessTokenScope", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccessTokenScope {
    Read,
    Book,
}

impl AccessTokenScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "READ",
            Self::Book => "BOOK",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateAccessTokenInput {
    pub name: String,
    pub scope: AccessTokenScope,
    pub expires_in_days: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccessTokenView {
    pub id: Uuid,
    pub name: String,
    pub scope: AccessTokenScope,
    pub prefix: String,
    pub created_at: String,
    pub expires_at: String,
    #[schema(required = true)]
    pub last_used_at: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccessTokenResponse {
    pub token: AccessTokenView,
    pub secret: String,
}

impl std::fmt::Debug for CreateAccessTokenResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateAccessTokenResponse")
            .field("token", &self.token)
            .field("secret", &"[REDACTED]")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccessTokenList {
    pub tokens: Vec<AccessTokenView>,
}

pub fn validate_create_access_token(value: &Value) -> Result<CreateAccessTokenInput, &'static str> {
    let obj = as_object(value)?;
    let Some(raw_name) = obj.get("name").and_then(Value::as_str) else {
        return Err(MSG_INVALID);
    };
    let name = js_trim(raw_name);
    if !(1..=50).contains(&name.chars().count()) {
        return Err(MSG_INVALID);
    }
    let scope = match obj.get("scope").and_then(Value::as_str) {
        Some("READ") => AccessTokenScope::Read,
        Some("BOOK") => AccessTokenScope::Book,
        _ => return Err(MSG_INVALID),
    };
    let expires_in_days = match obj.get("expiresInDays").and_then(Value::as_f64) {
        Some(30.0) => 30,
        Some(90.0) => 90,
        _ => return Err(MSG_INVALID),
    };
    if obj
        .keys()
        .any(|key| !matches!(key.as_str(), "name" | "scope" | "expiresInDays"))
    {
        return Err(MSG_INVALID);
    }
    Ok(CreateAccessTokenInput {
        name: name.to_owned(),
        scope,
        expires_in_days,
    })
}
