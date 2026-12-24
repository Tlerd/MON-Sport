use std::path::{Path, PathBuf};

use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};

use crate::config::Config;
use crate::static_files::{build_file_response, read_under};

const IMMUTABLE_CACHE: &str = "public, max-age=31536000, immutable";
const REVALIDATE_CACHE: &str = "no-cache";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StaticDirs {
    pub web_dist: Option<PathBuf>,
    pub mobile_dist: Option<PathBuf>,
}

impl From<&Config> for StaticDirs {
    fn from(config: &Config) -> Self {
        Self {
            web_dist: config.web_dist.clone(),
            mobile_dist: config.mobile_dist.clone(),
        }
    }
}

fn cache_control_for(rel: &str) -> &'static str {
    if rel.starts_with("assets/") || rel.starts_with("_expo/static/") {
        IMMUTABLE_CACHE
    } else {
        REVALIDATE_CACHE
    }
}

fn parse_accept_entry(entry: &str) -> Option<(&str, f32)> {
    let mut parts = entry.split(';');
    let media = parts.next()?.trim();
    if media.is_empty() {
        return None;
    }
    let mut quality = 1.0_f32;
    for param in parts {
        let Some((key, val)) = param.trim().split_once('=') else {
            continue;
        };
        if key.trim().eq_ignore_ascii_case("q") {
            quality = val.trim().parse::<f32>().ok()?.clamp(0.0, 1.0);
        }
    }
    Some((media, quality))
}

fn best_quality(ranges: &[(&str, f32)], ty: &str, sub: &str) -> f32 {
    let mut best = (0_u8, 0.0_f32);
    for &(range, q) in ranges {
        let Some((r_ty, r_sub)) = range.split_once('/') else {
            continue;
        };
        let spec = if r_ty.eq_ignore_ascii_case(ty) && r_sub.eq_ignore_ascii_case(sub) {
            3
        } else if r_ty.eq_ignore_ascii_case(ty) && r_sub == "*" {
            2
        } else if r_ty == "*" && r_sub == "*" {
            1
        } else {
            continue;
        };
        if spec > best.0 || (spec == best.0 && q > best.1) {
            best = (spec, q);
        }
    }
    best.1
}

pub fn accepts_html(headers: &HeaderMap) -> bool {
    let Some(raw) = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let ranges: Vec<(&str, f32)> = raw.split(',').filter_map(parse_accept_entry).collect();
    if ranges.is_empty() {
        return false;
    }
    let html_q = best_quality(&ranges, "text", "html");
    let json_q = best_quality(&ranges, "application", "json");
    html_q > 0.0 && html_q >= json_q
}

async fn serve_index(
    root: &Path,
    method: &Method,
    headers: &HeaderMap,
    frame_deny: bool,
) -> Option<Response> {
    let (_, file_path, bytes) =
        read_under(root.to_path_buf(), "index.html".to_owned(), false).await?;
    Some(build_file_response(
        method,
        headers,
        &file_path,
        bytes,
        REVALIDATE_CACHE,
        frame_deny,
    ))
}

async fn try_mobile(
    mobile_dir: &Path,
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
) -> Option<Response> {
    let path = uri.path();
    if path == "/app" {
        let target = match uri.query() {
            Some(q) => format!("/app/?{q}"),
            None => "/app/".to_owned(),
        };
        let location = HeaderValue::from_str(&target).ok()?;
        return Some(
            (
                StatusCode::MOVED_PERMANENTLY,
                [(header::LOCATION, location)],
            )
                .into_response(),
        );
    }
    if *method != Method::GET && *method != Method::HEAD {
        return None;
    }
    let lower = path.to_ascii_lowercase();
    if lower != "/app/" && !lower.starts_with("/app/") {
        return None;
    }
    if let Some(rel_raw) = path.get(5..)
        && !rel_raw.is_empty()
        && let Some((rel, file_path, bytes)) =
            read_under(mobile_dir.to_path_buf(), rel_raw.to_owned(), false).await
    {
        return Some(build_file_response(
            method,
            headers,
            &file_path,
            bytes,
            cache_control_for(&rel),
            false,
        ));
    }
    if !path.contains('.') && accepts_html(headers) {
        return serve_index(mobile_dir, method, headers, false).await;
    }
    None
}

async fn try_web(
    web_dir: &Path,
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
) -> Option<Response> {
    if *method != Method::GET && *method != Method::HEAD {
        return None;
    }
    let path = uri.path();
    let lower = path.to_ascii_lowercase();
    if lower == "/api" || lower.starts_with("/api/") {
        return None;
    }
    let rel_raw = path.strip_prefix('/').unwrap_or(path);
    if let Some((rel, file_path, bytes)) =
        read_under(web_dir.to_path_buf(), rel_raw.to_owned(), true).await
    {
        return Some(build_file_response(
            method,
            headers,
            &file_path,
            bytes,
            cache_control_for(&rel),
            false,
        ));
    }
    if !path.contains('.') && accepts_html(headers) {
        let frame_deny = lower == "/ket-noi-ai" || lower.starts_with("/ket-noi-ai/");
        return serve_index(web_dir, method, headers, frame_deny).await;
    }
    None
}

pub async fn serve_static_or_spa(
    dirs: &StaticDirs,
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
) -> Option<Response> {
    if let Some(mobile_dir) = &dirs.mobile_dist
        && let Some(response) = try_mobile(mobile_dir, method, uri, headers).await
    {
        return Some(response);
    }
    if let Some(web_dir) = &dirs.web_dist
        && let Some(response) = try_web(web_dir, method, uri, headers).await
    {
        return Some(response);
    }
    None
}
