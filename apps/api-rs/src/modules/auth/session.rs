use axum::http::{HeaderMap, header};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE: &str = "session";
pub const SESSION_MS: i64 = 30 * 24 * 60 * 60 * 1000;
pub const SESSION_MAX_AGE_SECS: i64 = 30 * 24 * 60 * 60;
const AUTH_THROTTLE_DOMAIN: &str = "auth-throttle";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionClaims {
    pub user_id: String,
    pub issued_at_ms: i64,
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Option<[u8; 32]> {
    let mut mac = HmacSha256::new_from_slice(key).ok()?;
    mac.update(data);
    Some(mac.finalize().into_bytes().into())
}

pub fn cookie_key(secret: &str, name: &str) -> Option<[u8; 32]> {
    hmac_sha256(secret.as_bytes(), name.as_bytes())
}

fn sign_with_key(payload: &str, key: &[u8; 32]) -> Option<String> {
    let digest = hmac_sha256(key, payload.as_bytes())?;
    Some(URL_SAFE_NO_PAD.encode(digest))
}

pub fn keyed_digest(secret: &str, value: &str) -> Option<String> {
    let key = hmac_sha256(secret.as_bytes(), AUTH_THROTTLE_DOMAIN.as_bytes())?;
    let digest = hmac_sha256(&key, value.as_bytes())?;
    Some(hex::encode(digest))
}

pub fn issue_session(secret: &str, user_id: &str, now_ms: i64) -> Option<String> {
    let key = cookie_key(secret, SESSION_COOKIE)?;
    let expires_at = now_ms.checked_add(SESSION_MS)?;
    let payload = format!("{user_id}.{expires_at}");
    let mac = sign_with_key(&payload, &key)?;
    Some(format!("{payload}.{mac}"))
}

pub fn read_session(secret: &str, value: Option<&str>, now_ms: i64) -> Option<SessionClaims> {
    let raw = value?;
    let parts: Vec<&str> = raw.split('.').collect();
    let [user_id, expiry, mac] = parts.as_slice() else {
        return None;
    };
    let key = cookie_key(secret, SESSION_COOKIE)?;
    let payload = format!("{user_id}.{expiry}");
    let expected = sign_with_key(&payload, &key)?;
    if !bool::from(expected.as_bytes().ct_eq(mac.as_bytes())) {
        return None;
    }
    let expires_at = expiry.parse::<i64>().ok()?;
    if expires_at <= now_ms {
        return None;
    }
    let issued_at_ms = expires_at.checked_sub(SESSION_MS)?;
    Some(SessionClaims {
        user_id: (*user_id).to_owned(),
        issued_at_ms,
    })
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn decode_uri_component(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = hex_val(*bytes.get(i + 1)?)?;
            let lo = hex_val(*bytes.get(i + 2)?)?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn cookie_value(header: Option<&str>, name: &str) -> Option<String> {
    let header = header?;
    for part in header.split(';') {
        let trimmed = part.trim();
        let (key, val) = match trimmed.split_once('=') {
            Some((k, v)) => (k, v),
            None => (trimmed, ""),
        };
        if key != name {
            continue;
        }
        return decode_uri_component(val);
    }
    None
}

pub fn cookie_value_from_headers(headers: &HeaderMap, name: &str) -> Option<String> {
    for value in headers.get_all(header::COOKIE) {
        let Ok(raw) = value.to_str() else {
            continue;
        };
        for part in raw.split(';') {
            let trimmed = part.trim();
            let (key, val) = match trimmed.split_once('=') {
                Some((k, v)) => (k, v),
                None => (trimmed, ""),
            };
            if key != name {
                continue;
            }
            return decode_uri_component(val);
        }
    }
    None
}

pub fn format_session_cookie(token: &str, now_ms: i64, secure: bool) -> String {
    let expires_ms = now_ms.saturating_add(SESSION_MS);
    let secs = u64::try_from(expires_ms.div_euclid(1000)).unwrap_or(0);
    let ts = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs);
    let expires = httpdate::fmt_http_date(ts);
    let secure_attr = if secure { "; Secure" } else { "" };
    format!(
        "{SESSION_COOKIE}={token}; Max-Age={SESSION_MAX_AGE_SECS}; Path=/; Expires={expires}; HttpOnly{secure_attr}; SameSite=Lax"
    )
}

pub fn clear_session_cookie() -> &'static str {
    "session=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT"
}
