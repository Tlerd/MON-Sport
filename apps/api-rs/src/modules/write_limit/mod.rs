use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::extract::client_ip;
use crate::modules::auth::session::{
    SESSION_COOKIE, SessionClaims, cookie_value_from_headers, read_session,
};
use crate::modules::auth::{ThrottleCounter, ThrottleService, ip_bucket, is_session_revoked};
use crate::shared::booking_time::to_unix_ms;
use crate::shared::messages::MSG_TOO_MANY_WRITES;

const SCOPE: &str = "/api/";
const SKIPPED_PREFIX: &str = "/api/__test/";
const OWN_THROTTLE: [&str; 1] = ["/api/mcp"];

fn is_write(method: &Method) -> bool {
    matches!(
        *method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    )
}

fn is_counted(request: &Request) -> bool {
    let path = request.uri().path();
    is_write(request.method()) && path.starts_with(SCOPE) && !path.starts_with(SKIPPED_PREFIX)
}

fn session(state: &AppState, request: &Request) -> Option<SessionClaims> {
    let path = request.uri().path().trim_end_matches('/');
    if OWN_THROTTLE.contains(&path) {
        return None;
    }
    let now_ms = i64::try_from(to_unix_ms(state.clock.now())).ok()?;
    let cookie = cookie_value_from_headers(request.headers(), SESSION_COOKIE);
    read_session(&state.auth.session_secret, cookie.as_deref(), now_ms)
}

#[derive(sqlx::FromRow)]
struct CallerRow {
    active: bool,
    #[sqlx(rename = "sessionsValidFromMs")]
    sessions_valid_from_ms: Option<i64>,
}

async fn live_user(db: &PgPool, claims: &SessionClaims) -> Result<Option<String>, AppError> {
    let Ok(id) = Uuid::parse_str(&claims.user_id) else {
        return Ok(None);
    };
    let row: Option<CallerRow> = sqlx::query_as(
        r#"SELECT ("lockedAt" IS NULL AND "deletedAt" IS NULL) AS active,
                  (EXTRACT(EPOCH FROM "sessionsValidFrom") * 1000)::bigint AS "sessionsValidFromMs"
           FROM "User" WHERE id = $1::text::uuid"#,
    )
    .bind(id.to_string())
    .fetch_optional(db)
    .await?;
    Ok(row
        .filter(|row| {
            row.active && !is_session_revoked(row.sessions_valid_from_ms, claims.issued_at_ms)
        })
        .map(|_| id.to_string()))
}

async fn retry_after(
    state: &AppState,
    ip: Option<String>,
    claims: Option<SessionClaims>,
) -> Result<Option<i64>, AppError> {
    let throttle = ThrottleService::new(&state.db, &*state.clock, &state.auth.session_secret);
    if let Some(claims) = claims
        && let Some(user) = live_user(&state.db, &claims).await?
    {
        let by_user = throttle.hit(ThrottleCounter::WriteUser, &user).await?;
        if by_user.is_some() {
            return Ok(by_user);
        }
    }
    throttle
        .hit(ThrottleCounter::WriteIp, &ip_bucket(ip.as_deref()))
        .await
}

pub async fn limit_writes(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if !is_counted(&request) {
        return next.run(request).await;
    }
    let ip = client_ip(request.headers(), request.extensions());
    let claims = session(&state, &request);
    match retry_after(&state, ip, claims).await {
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
