use axum::Router;
use axum::extract::{OriginalUri, Request};
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::middleware::{from_fn, map_request};
use axum::response::IntoResponse;

use crate::error::AppError;
use crate::security_headers::security_headers;
use crate::serve_web::{StaticDirs, serve_static_or_spa};

fn strip_trailing_slash(uri: &Uri) -> Option<Uri> {
    let raw_path = uri.path();
    if !(raw_path.starts_with("/api/") || raw_path.starts_with("/.well-known/")) {
        return None;
    }
    let path = raw_path.strip_suffix('/')?;
    if path.is_empty() || path.ends_with('/') {
        return None;
    }
    let target = match uri.query() {
        Some(query) => format!("{path}?{query}"),
        None => path.to_owned(),
    };
    let mut parts = uri.clone().into_parts();
    parts.path_and_query = Some(target.parse().ok()?);
    Uri::from_parts(parts).ok()
}

async fn normalize(mut request: Request) -> Request {
    if let Some(uri) = strip_trailing_slash(request.uri()) {
        *request.uri_mut() = uri;
    }
    request
}

async fn no_route(method: Method, OriginalUri(uri): OriginalUri) -> AppError {
    AppError::nestjs(
        StatusCode::NOT_FOUND,
        "Not Found",
        &format!("Cannot {method} {uri}"),
    )
}

pub fn express_parity_with_static(routes: Router, static_dirs: StaticDirs) -> Router {
    let routes = routes
        .fallback(
            move |method: Method, OriginalUri(uri): OriginalUri, headers: HeaderMap| async move {
                match serve_static_or_spa(&static_dirs, &method, &uri, &headers).await {
                    Some(response) => response,
                    None => no_route(method, OriginalUri(uri)).await.into_response(),
                }
            },
        )
        .method_not_allowed_fallback(no_route);
    Router::new()
        .fallback_service(routes)
        .layer(map_request(normalize))
        .layer(from_fn(security_headers))
}

pub fn express_parity(routes: Router) -> Router {
    express_parity_with_static(routes, StaticDirs::default())
}
