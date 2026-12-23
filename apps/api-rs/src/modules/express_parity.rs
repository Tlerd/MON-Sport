use axum::Router;
use axum::extract::{OriginalUri, Request};
use axum::http::{Method, StatusCode, Uri};
use axum::middleware::map_request;

use crate::error::AppError;

fn strip_trailing_slash(uri: &Uri) -> Option<Uri> {
    let path = uri.path().strip_suffix('/')?;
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

pub fn express_parity(routes: Router) -> Router {
    let routes = routes
        .fallback(no_route)
        .method_not_allowed_fallback(no_route);
    Router::new()
        .fallback_service(routes)
        .layer(map_request(normalize))
}
