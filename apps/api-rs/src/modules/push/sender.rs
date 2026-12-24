use std::future::Future;
use std::time::Duration;

use web_push_native::p256::PublicKey;
use web_push_native::{Auth, WebPushBuilder};

use crate::shared::push::is_allowed_push_endpoint;

use super::vapid::{Vapid, decode_key};

const TTL: Duration = Duration::from_secs(3_600);
const AUTH_BYTES: usize = 16;

#[derive(Clone, PartialEq, Eq)]
pub struct PushTarget {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    Timeout,
    Network,
    Invalid,
}

impl SendError {
    pub fn describe(self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::Network => "network",
            Self::Invalid => "invalid key data",
        }
    }
}

pub trait PushSender: Send + Sync + 'static {
    fn send(
        &self,
        target: &PushTarget,
        payload: &str,
        vapid: &Vapid,
        timeout: Duration,
    ) -> impl Future<Output = Result<u16, SendError>> + Send;
}

pub fn build_request(
    target: &PushTarget,
    payload: &str,
    vapid: &Vapid,
) -> Result<axum::http::Request<Vec<u8>>, SendError> {
    let endpoint = target.endpoint.parse().map_err(|_| SendError::Invalid)?;
    let device = decode_key(&target.p256dh)
        .and_then(|bytes| PublicKey::from_sec1_bytes(&bytes).ok())
        .ok_or(SendError::Invalid)?;
    let auth = decode_key(&target.auth)
        .filter(|bytes| bytes.len() == AUTH_BYTES)
        .ok_or(SendError::Invalid)?;
    let key_pair = vapid.key_pair().ok_or(SendError::Invalid)?;
    let mut request = WebPushBuilder::new(endpoint, device, Auth::clone_from_slice(&auth))
        .with_valid_duration(TTL)
        .with_vapid(&key_pair, &vapid.subject)
        .build(payload.as_bytes().to_vec())
        .map_err(|_| SendError::Invalid)?;
    request
        .headers_mut()
        .insert("urgency", axum::http::HeaderValue::from_static("high"));
    Ok(request)
}

#[derive(Clone)]
pub struct WebPushSender {
    client: reqwest::Client,
}

impl WebPushSender {
    pub fn new() -> Result<Self, reqwest::Error> {
        Ok(Self {
            client: reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .no_proxy()
                .https_only(true)
                .build()?,
        })
    }
}

impl PushSender for WebPushSender {
    async fn send(
        &self,
        target: &PushTarget,
        payload: &str,
        vapid: &Vapid,
        timeout: Duration,
    ) -> Result<u16, SendError> {
        if !is_allowed_push_endpoint(&target.endpoint) {
            return Ok(400);
        }
        let request = build_request(target, payload, vapid)?;
        let (parts, body) = request.into_parts();
        let response = self
            .client
            .post(&target.endpoint)
            .headers(parts.headers)
            .body(body)
            .timeout(timeout)
            .send()
            .await
            .map_err(|error| {
                if error.is_timeout() {
                    SendError::Timeout
                } else {
                    SendError::Network
                }
            })?;
        Ok(response.status().as_u16())
    }
}
