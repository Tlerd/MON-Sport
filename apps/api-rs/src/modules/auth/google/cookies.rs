use axum::http::HeaderMap;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use subtle::ConstantTimeEq;

use crate::modules::auth::session::{
    cookie_key, cookie_value_from_headers, format_cookie, sign_with_key,
};

const COOKIE_PATH: &str = "/api/auth/google";

pub(super) trait Payload: Serialize + DeserializeOwned {
    const COOKIE: &'static str;
    const MAX_AGE_SECS: i64;
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum FlowMode {
    Login,
    Link,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FlowPayload {
    pub state: String,
    pub nonce: String,
    pub code_verifier: String,
    pub mode: FlowMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct PendingPayload {
    pub sub: String,
    pub email: Option<String>,
    pub name: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct VerifyPayload {
    pub user_id: String,
    pub sub: String,
}

impl Payload for FlowPayload {
    const COOKIE: &'static str = "google_flow";
    const MAX_AGE_SECS: i64 = 10 * 60;
}

impl Payload for PendingPayload {
    const COOKIE: &'static str = "google_pending";
    const MAX_AGE_SECS: i64 = 30 * 60;
}

impl Payload for VerifyPayload {
    const COOKIE: &'static str = "google_verify";
    const MAX_AGE_SECS: i64 = 10 * 60;
}

fn signature<T: Payload>(secret: &str, data: &str) -> Option<String> {
    sign_with_key(data, &cookie_key(secret, T::COOKIE)?)
}

pub(super) fn set<T: Payload>(
    secret: &str,
    payload: &T,
    now_ms: i64,
    secure: bool,
) -> Option<String> {
    let mut value = serde_json::to_value(payload).ok()?;
    let fields = value.as_object_mut()?;
    fields.insert("typ".to_owned(), json!(T::COOKIE));
    let expires_ms = now_ms.checked_add(T::MAX_AGE_SECS * 1000)?;
    fields.insert("exp".to_owned(), json!(expires_ms));
    let data = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&value).ok()?);
    let signed = format!("{data}.{}", signature::<T>(secret, &data)?);
    Some(format_cookie(
        T::COOKIE,
        &signed,
        COOKIE_PATH,
        T::MAX_AGE_SECS,
        now_ms,
        secure,
    ))
}

pub(super) fn clear<T: Payload>() -> String {
    format!(
        "{}=; Path={COOKIE_PATH}; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
        T::COOKIE
    )
}

pub(super) fn read<T: Payload>(secret: &str, headers: &HeaderMap, now_ms: i64) -> Option<T> {
    let raw = cookie_value_from_headers(headers, T::COOKIE)?;
    let (data, mac) = raw.split_once('.')?;
    let expected = signature::<T>(secret, data)?;
    if !bool::from(expected.as_bytes().ct_eq(mac.as_bytes())) {
        return None;
    }
    let value: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(data).ok()?).ok()?;
    if value.get("typ").and_then(Value::as_str) != Some(T::COOKIE) {
        return None;
    }
    if value.get("exp").and_then(Value::as_i64)? <= now_ms {
        return None;
    }
    serde_json::from_value(value).ok()
}
