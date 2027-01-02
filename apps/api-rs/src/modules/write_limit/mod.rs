use axum::extract::{Request, State};
use axum::http::{Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::extract::client_ip;
use crate::modules::auth::session::{SESSION_COOKIE, cookie_value_from_headers, read_session};
use crate::modules::auth::{ThrottleCounter, ThrottleService, ip_bucket};
use crate::shared::booking_time::to_unix_ms;
use crate::shared::messages::MSG_TOO_MANY_WRITES;

const SKIPPED_PREFIX: &str = "/api/__test/";

fn is_write(method: &Method) -> bool {
    matches!(
        *method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    )
}

fn caller(state: &AppState, request: &Request) -> Option<String> {
    let headers = request.headers();
    let now_ms = i64::try_from(to_unix_ms(state.clock.now())).ok()?;
    let cookie = cookie_value_from_headers(headers, SESSION_COOKIE);
    if let Some(claims) = read_session(&state.auth.session_secret, cookie.as_deref(), now_ms) {
        return Some(format!("user:{}", claims.user_id));
    }
    let bearer = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    Some(format!("token:{}", bearer.trim()))
}

async fn retry_after(
    state: &AppState,
    ip: Option<String>,
    who: Option<String>,
) -> Result<Option<i64>, AppError> {
    let throttle = ThrottleService::new(&state.db, &*state.clock, &state.auth.session_secret);
    let by_ip = throttle
        .hit(ThrottleCounter::WriteIp, &ip_bucket(ip.as_deref()))
        .await?;
    if by_ip.is_some() {
        return Ok(by_ip);
    }
    match who {
        Some(who) => throttle.hit(ThrottleCounter::WriteCaller, &who).await,
        None => Ok(None),
    }
}

pub async fn limit_writes(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if !is_write(request.method()) || request.uri().path().starts_with(SKIPPED_PREFIX) {
        return next.run(request).await;
    }
    let ip = client_ip(request.headers(), request.extensions());
    let who = caller(&state, &request);
    match retry_after(&state, ip, who).await {
        Ok(None) => next.run(request).await,
        Ok(Some(seconds)) => {
            AppError::too_many_requests(seconds, MSG_TOO_MANY_WRITES).into_response()
        }
        Err(_) => {
            eprintln!("Write limit skipped: the throttle store did not answer");
            next.run(request).await
        }
    }
}
