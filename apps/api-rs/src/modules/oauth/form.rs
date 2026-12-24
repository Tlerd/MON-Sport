use std::borrow::Cow;
use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::http::{HeaderMap, StatusCode, header};
use serde_json::json;
use url::form_urlencoded;

use crate::error::AppError;
use crate::modules::auth::extract::{MAX_JSON_BYTES, too_large};

const PAIR_LIMIT: usize = 1000;
const FORM_TYPE: &str = "application/x-www-form-urlencoded";

pub type Fields = HashMap<String, String>;

fn unique<'a>(pairs: impl Iterator<Item = (Cow<'a, str>, Cow<'a, str>)>) -> Option<Fields> {
    let mut fields = Fields::new();
    for (key, value) in pairs {
        if fields
            .insert(key.into_owned(), value.into_owned())
            .is_some()
        {
            return None;
        }
    }
    Some(fields)
}

pub fn query_fields(query: Option<&str>) -> Option<Fields> {
    let segments: Vec<&str> = query.unwrap_or("").split('&').take(PAIR_LIMIT).collect();
    unique(form_urlencoded::parse(segments.join("&").as_bytes()))
}

fn refuse(status: StatusCode, message: String) -> AppError {
    AppError::Http {
        status,
        body: json!({ "statusCode": status.as_u16(), "message": message }),
    }
}

fn form_charset(headers: &HeaderMap) -> Option<Option<String>> {
    let raw = headers.get(header::CONTENT_TYPE)?.to_str().ok()?;
    let mut parts = raw.split(';');
    if !parts.next()?.trim().eq_ignore_ascii_case(FORM_TYPE) {
        return None;
    }
    let charset = parts.find_map(|part| {
        let (name, value) = part.split_once('=')?;
        name.trim()
            .eq_ignore_ascii_case("charset")
            .then(|| value.trim().trim_matches('"').to_ascii_lowercase())
    });
    Some(charset)
}

pub fn read_form(
    headers: &HeaderMap,
    body: Result<Bytes, BytesRejection>,
) -> Result<Option<Fields>, AppError> {
    let bytes = body.map_err(|rejection| {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            too_large()
        } else {
            refuse(rejection.status(), "request aborted".to_owned())
        }
    })?;
    if bytes.len() > MAX_JSON_BYTES {
        return Err(too_large());
    }
    let Some(charset) = form_charset(headers) else {
        return Ok(None);
    };
    if let Some(other) = charset.filter(|c| c != "utf-8" && c != "iso-8859-1") {
        return Err(refuse(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            format!("unsupported charset \"{}\"", other.to_ascii_uppercase()),
        ));
    }
    if bytes.split(|&b| b == b'&').count() > PAIR_LIMIT {
        return Err(refuse(
            StatusCode::PAYLOAD_TOO_LARGE,
            "too many parameters".to_owned(),
        ));
    }
    let pairs = form_urlencoded::parse(&bytes).filter(|(key, _)| !key.is_empty());
    let fields = unique(pairs);
    Ok(fields.filter(|fields| !fields.keys().any(|key| key.contains('['))))
}
