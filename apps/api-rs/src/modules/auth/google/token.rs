use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use serde_json::{Map, Value};
use time::OffsetDateTime;

use super::config::GoogleConfig;
use super::provider::{Provider, http_client};

const CLOCK_TOLERANCE_SECS: f64 = 30.0;

pub(super) struct Identity {
    pub sub: String,
    pub email: Option<String>,
    pub name: String,
}

pub(super) struct Grant<'a> {
    pub config: &'a GoogleConfig,
    pub provider: &'a Provider,
    pub code: &'a str,
    pub code_verifier: &'a str,
    pub redirect_uri: &'a str,
    pub nonce: &'a str,
}

impl Grant<'_> {
    pub(super) async fn redeem(&self) -> Option<Identity> {
        let id_token = self.id_token().await?;
        let now = OffsetDateTime::now_utc().unix_timestamp();
        self.identity(&id_token, now as f64)
    }

    async fn id_token(&self) -> Option<String> {
        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("redirect_uri", self.redirect_uri)
            .append_pair("code", self.code)
            .append_pair("code_verifier", self.code_verifier)
            .append_pair("grant_type", "authorization_code")
            .append_pair("client_id", &self.config.client_id)
            .append_pair("client_secret", &self.config.client_secret)
            .finish();
        let response = http_client()?
            .post(&self.provider.token_endpoint)
            .header(ACCEPT, "application/json")
            .header(
                CONTENT_TYPE,
                "application/x-www-form-urlencoded;charset=UTF-8",
            )
            .body(form)
            .send()
            .await
            .ok()?;
        if response.status() != reqwest::StatusCode::OK {
            return None;
        }
        let reply: Value = serde_json::from_slice(&response.bytes().await.ok()?).ok()?;
        id_token_of(reply.as_object()?)
    }

    fn identity(&self, id_token: &str, now: f64) -> Option<Identity> {
        let parts: Vec<&str> = id_token.split('.').collect();
        let [header, claims, _] = parts.as_slice() else {
            return None;
        };
        let header = segment(header)?;
        let algorithm = header.get("alg")?.as_str()?;
        let allowed = match self
            .provider
            .id_token_signing_alg_values_supported
            .as_array()
        {
            Some(list) => list.iter().any(|name| name.as_str() == Some(algorithm)),
            None => algorithm == "RS256",
        };
        if !allowed || header.contains_key("crit") {
            return None;
        }

        let claims = segment(claims)?;
        check_times(&claims, now)?;
        check_audience(&claims, &self.config.client_id)?;
        if claims.get("iss")?.as_str()? != self.provider.issuer
            || claims.get("nonce")?.as_str()? != self.nonce
        {
            return None;
        }
        let sub = claims.get("sub")?.as_str().filter(|sub| !sub.is_empty())?;
        let verified = claims
            .get("email_verified")
            .is_some_and(|flag| flag == &Value::Bool(true) || flag.as_str() == Some("true"));
        let email = claims.get("email").and_then(Value::as_str);
        let name = claims.get("name").and_then(Value::as_str);
        Some(Identity {
            sub: sub.to_owned(),
            email: email.filter(|_| verified).map(str::to_owned),
            name: name.unwrap_or_default().to_owned(),
        })
    }
}

fn filled(value: Option<&Value>) -> Option<&str> {
    value?.as_str().filter(|text| !text.is_empty())
}

fn id_token_of(reply: &Map<String, Value>) -> Option<String> {
    filled(reply.get("access_token"))?;
    let kind = filled(reply.get("token_type"))?.to_ascii_lowercase();
    if kind != "bearer" && kind != "dpop" {
        return None;
    }
    if let Some(expires) = reply.get("expires_in") {
        let seconds = expires
            .as_f64()
            .or_else(|| expires.as_str()?.trim().parse().ok())?;
        if !seconds.is_finite() || seconds < 0.0 {
            return None;
        }
    }
    if let Some(refresh) = reply.get("refresh_token") {
        filled(Some(refresh))?;
    }
    if reply.get("scope").is_some_and(|scope| !scope.is_string()) {
        return None;
    }
    filled(reply.get("id_token")).map(str::to_owned)
}

fn segment(part: &str) -> Option<Map<String, Value>> {
    let bytes = URL_SAFE_NO_PAD.decode(part.trim_end_matches('=')).ok()?;
    match serde_json::from_slice(&bytes).ok()? {
        Value::Object(fields) => Some(fields),
        _ => None,
    }
}

fn check_times(claims: &Map<String, Value>, now: f64) -> Option<()> {
    let expires = claims.get("exp")?.as_f64()?;
    claims.get("iat")?.as_f64()?;
    if expires <= now - CLOCK_TOLERANCE_SECS {
        return None;
    }
    if let Some(not_before) = claims.get("nbf")
        && not_before.as_f64()? > now + CLOCK_TOLERANCE_SECS
    {
        return None;
    }
    if let Some(authenticated) = claims.get("auth_time")
        && authenticated.as_f64()? < 0.0
    {
        return None;
    }
    Some(())
}

fn check_audience(claims: &Map<String, Value>, client_id: &str) -> Option<()> {
    let is_us = |value: &Value| value.as_str() == Some(client_id);
    match claims.get("aud")? {
        Value::Array(list) => {
            let known = list.iter().any(is_us);
            let shared = list.len() != 1 && !claims.get("azp").is_some_and(is_us);
            (known && !shared).then_some(())
        }
        single => is_us(single).then_some(()),
    }
}
