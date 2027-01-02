use std::convert::Infallible;
use std::net::SocketAddr;

use axum::body::Bytes;
use axum::extract::{ConnectInfo, FromRequest, FromRequestParts, Request};
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderMap, StatusCode, header};
use serde_json::{Map, Value, json};

use crate::error::AppError;
use crate::shared::messages::MSG_INVALID;

pub const MAX_JSON_BYTES: usize = 100 * 1024;

pub struct ClientIp(pub Option<String>);

pub struct ClientMeta {
    pub raw_ip: Option<String>,
    pub ip: String,
    pub source_port: Option<i32>,
}

fn last_header_segment<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a [u8]> {
    let mut last: Option<&[u8]> = None;
    for value in headers.get_all(name) {
        for segment in value.as_bytes().split(|&b| b == b',') {
            let trimmed = segment.trim_ascii();
            if !trimmed.is_empty() {
                last = Some(trimmed);
            }
        }
    }
    last
}

pub fn client_ip(headers: &HeaderMap, extensions: &Extensions) -> Option<String> {
    let from_xff = last_header_segment(headers, "x-forwarded-for").map(|bytes| {
        match std::str::from_utf8(bytes) {
            Ok(s) => s.to_owned(),
            Err(_) => "invalid".to_owned(),
        }
    });
    from_xff.or_else(|| {
        extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ci| ci.0.ip().to_string())
    })
}

fn extract_client_ip(parts: &Parts) -> Option<String> {
    client_ip(&parts.headers, &parts.extensions)
}

fn parse_mapped_ipv4(ip: &str) -> Option<&str> {
    let prefix = ip.get(..7)?;
    if !prefix.eq_ignore_ascii_case("::ffff:") {
        return None;
    }
    let rest = ip.get(7..)?;
    let mut parts = rest.split('.');
    for _ in 0..4 {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    parts.next().is_none().then_some(rest)
}

fn normalize_event_ip(ip: Option<&str>) -> String {
    let Some(ip) = ip.filter(|s| !s.is_empty()) else {
        return "unknown".to_owned();
    };
    if let Some(v4) = parse_mapped_ipv4(ip) {
        return v4.to_owned();
    }
    ip.to_owned()
}

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(extract_client_ip(parts)))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ClientMeta {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let raw_ip = extract_client_ip(parts);
        let ip = normalize_event_ip(raw_ip.as_deref());
        Ok(Self {
            raw_ip,
            ip,
            source_port: None,
        })
    }
}

fn is_json_content_type(headers: &HeaderMap) -> bool {
    let Some(raw) = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    let media_type = raw.split(';').next().unwrap_or("").trim();
    let Some((ty, sub)) = media_type.split_once('/') else {
        return false;
    };
    ty.eq_ignore_ascii_case("application")
        && (sub.eq_ignore_ascii_case("json")
            || (sub.len() > 5 && sub[sub.len() - 5..].eq_ignore_ascii_case("+json")))
}

pub(crate) fn too_large() -> AppError {
    AppError::Http {
        status: StatusCode::PAYLOAD_TOO_LARGE,
        body: json!({ "statusCode": 413, "message": "request entity too large" }),
    }
}

async fn read_json<S: Send + Sync>(req: Request, state: &S) -> Result<Option<Value>, AppError> {
    let is_json = is_json_content_type(req.headers());
    let is_framed = req.headers().contains_key(header::CONTENT_LENGTH)
        || req.headers().contains_key(header::TRANSFER_ENCODING);
    let bytes = Bytes::from_request(req, state).await.map_err(|rej| {
        if rej.status() == StatusCode::PAYLOAD_TOO_LARGE {
            too_large()
        } else {
            AppError::bad_request(MSG_INVALID)
        }
    })?;
    if bytes.len() > MAX_JSON_BYTES {
        return Err(too_large());
    }
    if !is_json || (bytes.is_empty() && !is_framed) {
        return Ok(None);
    }
    if bytes.is_empty() {
        return Ok(Some(Value::Object(Map::new())));
    }
    serde_json::from_slice::<Value>(&bytes)
        .map(Some)
        .map_err(|_| AppError::bad_request(MSG_INVALID))
}

pub struct JsonBody(pub Value);

impl<S: Send + Sync> FromRequest<S> for JsonBody {
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let value = read_json(req, state).await?;
        Ok(Self(value.unwrap_or_else(|| Value::Object(Map::new()))))
    }
}

pub struct SentJsonBody(pub Value);

impl<S: Send + Sync> FromRequest<S> for SentJsonBody {
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let value = read_json(req, state).await?;
        Ok(Self(value.unwrap_or(Value::Null)))
    }
}
