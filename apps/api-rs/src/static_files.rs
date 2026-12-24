use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};

use crate::security_headers::deny_framing;

fn content_type_for(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs" | "cjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json; charset=utf-8",
        Some("webmanifest") => "application/manifest+json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("txt") => "text/plain; charset=utf-8",
        Some("xml") => "application/xml; charset=utf-8",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(input: &str) -> Option<String> {
    let raw = input.as_bytes();
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' {
            let hi = hex_nibble(*raw.get(i + 1)?)?;
            let lo = hex_nibble(*raw.get(i + 2)?)?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(raw[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn safe_relative_segments(rel_raw: &str) -> Option<Vec<String>> {
    let decoded = percent_decode(rel_raw)?;
    if decoded.contains('\0') || decoded.contains('\\') {
        return None;
    }
    let mut segments = Vec::new();
    for segment in decoded.split('/') {
        if segment.is_empty() {
            continue;
        }
        if segment == "." || segment == ".." {
            return None;
        }
        segments.push(segment.to_owned());
    }
    Some(segments)
}

fn read_under_sync(
    root: &Path,
    rel_raw: &str,
    allow_dir_index: bool,
) -> Option<(String, PathBuf, Vec<u8>)> {
    let segments = safe_relative_segments(rel_raw)?;
    let canonical_root = std::fs::canonicalize(root).ok()?;
    let mut candidate = canonical_root.clone();
    for segment in &segments {
        candidate.push(segment);
    }
    let canonical_target = std::fs::canonicalize(&candidate).ok()?;
    if !canonical_target.starts_with(&canonical_root) {
        return None;
    }
    let metadata = std::fs::metadata(&canonical_target).ok()?;
    if metadata.is_file() {
        let bytes = std::fs::read(&canonical_target).ok()?;
        return Some((segments.join("/"), canonical_target, bytes));
    }
    if allow_dir_index && metadata.is_dir() {
        let canonical_index = std::fs::canonicalize(canonical_target.join("index.html")).ok()?;
        if canonical_index.starts_with(&canonical_root)
            && std::fs::metadata(&canonical_index).ok()?.is_file()
        {
            let bytes = std::fs::read(&canonical_index).ok()?;
            let rel = if segments.is_empty() {
                "index.html".to_owned()
            } else {
                format!("{}/index.html", segments.join("/"))
            };
            return Some((rel, canonical_index, bytes));
        }
    }
    None
}

pub async fn read_under(
    root: PathBuf,
    rel_raw: String,
    allow_dir_index: bool,
) -> Option<(String, PathBuf, Vec<u8>)> {
    tokio::task::spawn_blocking(move || read_under_sync(&root, &rel_raw, allow_dir_index))
        .await
        .ok()
        .flatten()
}

fn compute_etag(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    format!(r#"W/"{:x}-{}""#, bytes.len(), hex::encode(&digest[..8]))
}

fn matches_if_none_match(headers: &HeaderMap, etag: &str) -> bool {
    let target = etag.strip_prefix("W/").unwrap_or(etag);
    headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|text| text.split(','))
        .map(str::trim)
        .any(|item| item == "*" || item.strip_prefix("W/").unwrap_or(item) == target)
}

pub fn build_file_response(
    method: &Method,
    headers: &HeaderMap,
    file_path: &Path,
    bytes: Vec<u8>,
    cache_control: &'static str,
    frame_deny: bool,
) -> Response {
    let etag = compute_etag(&bytes);
    let not_modified = matches_if_none_match(headers, &etag);
    let mut response = if not_modified {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        let len = bytes.len();
        let body = if *method == Method::HEAD {
            Body::empty()
        } else {
            Body::from(bytes)
        };
        let mut res = Response::new(body);
        *res.status_mut() = StatusCode::OK;
        res.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static(content_type_for(file_path)),
        );
        if let Ok(value) = HeaderValue::from_str(&len.to_string()) {
            res.headers_mut().insert(header::CONTENT_LENGTH, value);
        }
        res
    };
    let res_headers = response.headers_mut();
    res_headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(cache_control),
    );
    if let Ok(value) = HeaderValue::from_str(&etag) {
        res_headers.insert(header::ETAG, value);
    }
    if frame_deny {
        deny_framing(res_headers);
    }
    response
}
