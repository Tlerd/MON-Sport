use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use url::Url;

const ALLOWED_HOSTS: [&str; 3] = [
    "fcm.googleapis.com",
    "updates.push.services.mozilla.com",
    "web.push.apple.com",
];
const ALLOWED_SUFFIXES: [&str; 3] = [
    ".push.apple.com",
    ".notify.windows.com",
    ".push.services.mozilla.com",
];
const ENDPOINT_MAX: usize = 2048;
const P256DH_MAX: usize = 200;
const AUTH_MAX: usize = 100;
const HOST_MAX: usize = 253;
const LABEL_MAX: usize = 63;
const LOGGED_HOST_MAX: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushPublicKeyResponse {
    pub public_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushPayload {
    pub title: String,
    pub body: String,
    pub notification_id: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct PushSubscribeRequest {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

fn is_canonical_host(host: &str) -> bool {
    let mut labels = 0;
    let valid = host.split('.').all(|label| {
        labels += 1;
        !label.is_empty()
            && label.len() <= LABEL_MAX
            && label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    });
    valid && labels >= 2 && host.len() <= HOST_MAX
}

pub fn is_allowed_push_endpoint(endpoint: &str) -> bool {
    let Ok(url) = Url::parse(endpoint) else {
        return false;
    };
    if url.as_str() != endpoint
        || url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    url.host_str().is_some_and(|host| {
        is_canonical_host(host)
            && (ALLOWED_HOSTS.contains(&host)
                || ALLOWED_SUFFIXES.iter().any(|suffix| host.ends_with(suffix)))
    })
}

fn within(text: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&text.encode_utf16().count())
}

fn text_field(obj: &Map<String, Value>, key: &str, min: usize, max: usize) -> Option<String> {
    let text = obj.get(key)?.as_str()?;
    within(text, min, max).then(|| text.to_owned())
}

pub fn validate_push_subscribe(value: &Value) -> Option<PushSubscribeRequest> {
    let obj = value.as_object()?;
    let endpoint = text_field(obj, "endpoint", 0, ENDPOINT_MAX)?;
    if !is_allowed_push_endpoint(&endpoint) {
        return None;
    }
    let keys = obj.get("keys")?.as_object()?;
    Some(PushSubscribeRequest {
        endpoint,
        p256dh: text_field(keys, "p256dh", 1, P256DH_MAX)?,
        auth: text_field(keys, "auth", 1, AUTH_MAX)?,
    })
}

pub fn validate_push_unsubscribe(value: &Value) -> Option<String> {
    text_field(value.as_object()?, "endpoint", 0, ENDPOINT_MAX)
}

pub fn refused_host(value: &Value) -> Option<String> {
    let endpoint = value.get("endpoint")?.as_str()?;
    if is_allowed_push_endpoint(endpoint) {
        return None;
    }
    let host = Url::parse(endpoint)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .filter(|host| !host.is_empty())
        .map(|host| host.chars().take(LOGGED_HOST_MAX).collect());
    Some(host.unwrap_or_else(|| "unparseable".to_owned()))
}
