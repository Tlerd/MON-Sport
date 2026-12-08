use std::convert::Infallible;
use std::net::SocketAddr;

use axum::body::Bytes;
use axum::extract::{ConnectInfo, FromRequest, FromRequestParts, Request};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use serde_json::{Map, Value};

use crate::error::AppError;
use crate::shared::messages::MSG_INVALID;

pub const MAX_JSON_BYTES: usize = 100 * 1024;

pub struct ClientIp(pub Option<String>);

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let mut last_segment: Option<&[u8]> = None;
        for value in parts.headers.get_all("x-forwarded-for") {
            for segment in value.as_bytes().split(|&b| b == b',') {
                let trimmed = segment.trim_ascii();
                if !trimmed.is_empty() {
                    last_segment = Some(trimmed);
                }
            }
        }
        let from_xff = last_segment.map(|bytes| match std::str::from_utf8(bytes) {
            Ok(s) => s.to_owned(),
            Err(_) => "invalid".to_owned(),
        });
        let ip = from_xff.or_else(|| {
            parts
                .extensions
                .get::<ConnectInfo<SocketAddr>>()
                .map(|ci| ci.0.ip().to_string())
        });
        Ok(Self(ip))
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

async fn read_json<S: Send + Sync>(req: Request, state: &S) -> Result<Option<Value>, AppError> {
    let is_json = is_json_content_type(req.headers());
    let is_framed = req.headers().contains_key(header::CONTENT_LENGTH)
        || req.headers().contains_key(header::TRANSFER_ENCODING);
    let bytes = Bytes::from_request(req, state).await.map_err(|rej| {
        if rej.status() == StatusCode::PAYLOAD_TOO_LARGE {
            AppError::nestjs(
                StatusCode::PAYLOAD_TOO_LARGE,
                "Payload Too Large",
                "request entity too large",
            )
        } else {
            AppError::bad_request(MSG_INVALID)
        }
    })?;
    if bytes.len() > MAX_JSON_BYTES {
        return Err(AppError::nestjs(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Payload Too Large",
            "request entity too large",
        ));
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
