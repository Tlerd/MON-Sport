use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use rand::rngs::OsRng;
use url::Url;
use uuid::Uuid;

use crate::shared::account::js_trim;
use crate::shared::oauth::{
    OAUTH_ACCESS_TTL_SECONDS, OAUTH_CONNECTION_MAX_DAYS, OAUTH_REFRESH_IDLE_DAYS,
};

pub const DAY_MS: i64 = 86_400_000;
pub const REQUEST_TTL_MS: i64 = 10 * 60_000;
pub const CODE_TTL_MS: i64 = 60_000;
pub const ACCESS_TTL_MS: i64 = OAUTH_ACCESS_TTL_SECONDS * 1000;
pub const REFRESH_IDLE_MS: i64 = OAUTH_REFRESH_IDLE_DAYS * DAY_MS;
pub const CONNECTION_MAX_MS: i64 = OAUTH_CONNECTION_MAX_DAYS * DAY_MS;
pub const LAST_USED_STEP_MS: i64 = 60_000;
pub const REUSE_GRACE_MS: i64 = 60_000;
pub const MAX_URL: usize = 500;
pub const MAX_TOKEN_LENGTH: usize = 100;

pub fn public_origin(raw: Option<&str>) -> Option<String> {
    let origin = js_trim(raw?).trim_end_matches('/');
    (!origin.is_empty()).then(|| origin.to_owned())
}

pub fn cimd_hosts(raw: Option<&str>) -> Vec<String> {
    raw.unwrap_or("claude.ai")
        .split(',')
        .map(|host| js_trim(host).to_lowercase())
        .filter(|host| !host.is_empty())
        .collect()
}

pub fn redirect_url(base: &str, params: &[(&str, Option<&str>)]) -> Option<String> {
    let mut url = Url::parse(base).ok()?;
    let mut pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    for (key, value) in params {
        let Some(value) = value else { continue };
        match pairs.iter().position(|(name, _)| name == key) {
            Some(first) => {
                pairs[first].1 = (*value).to_owned();
                let mut index = 0;
                pairs.retain(|(name, _)| {
                    let keep = index <= first || name != key;
                    index += 1;
                    keep
                });
            }
            None => pairs.push(((*key).to_owned(), (*value).to_owned())),
        }
    }
    url.query_pairs_mut().clear().extend_pairs(&pairs);
    Some(url.into())
}

pub fn mint(prefix: &str) -> String {
    let mut random = [0u8; 32];
    OsRng.fill_bytes(&mut random);
    format!("{prefix}{}", URL_SAFE_NO_PAD.encode(random))
}

pub fn is_uuid(raw: &str) -> bool {
    raw.len() == 36 && Uuid::try_parse(raw).is_ok()
}

pub fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}
