use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::app::{AppState, AuthState};
use crate::error::AppError;
use crate::shared::account::{validate_consent, validate_login, validate_register};
use crate::shared::booking::{Role, SessionUser};
use crate::shared::booking_time::to_unix_ms;
use crate::shared::messages::{
    LEGAL_DOCS_VERSION, MSG_ACCOUNT_LOCKED, MSG_BAD_CREDENTIALS, MSG_INVALID,
    MSG_TOO_MANY_ATTEMPTS, MSG_UNAUTHORIZED,
};

use super::accounts::create_user;
use super::events::{AuthEventKind, record_auth_event, record_logout_if_valid};
use super::extract::{ClientMeta, JsonBody, SentJsonBody};
use super::guard::{AuthUser, OwnerUserStaff, RoleGuard, compute_session_user};
use super::session::{
    SESSION_COOKIE, clear_session_cookie, cookie_value_from_headers, format_session_cookie,
    issue_session, read_session,
};
use super::throttle::ThrottleService;

#[derive(sqlx::FromRow)]
struct LoginUserRow {
    id: String,
    name: String,
    role: Role,
    #[sqlx(rename = "consentVersion")]
    consent_version: Option<String>,
    #[sqlx(rename = "passwordHash")]
    password_hash: Option<String>,
    locked: bool,
    deleted: bool,
}

#[derive(sqlx::FromRow)]
struct ConsentUserRow {
    id: String,
    name: String,
    role: Role,
    #[sqlx(rename = "consentVersion")]
    consent_version: Option<String>,
}

fn start_session_headers(
    auth: &AuthState,
    user_id: &str,
    now: OffsetDateTime,
) -> Result<HeaderMap, AppError> {
    let now_ms = i64::try_from(to_unix_ms(now))
        .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Clock out of range"))?;
    let token = issue_session(&auth.session_secret, user_id, now_ms).ok_or_else(|| {
        AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Session sign failed")
    })?;
    let cookie = format_session_cookie(&token, now_ms, auth.secure_cookies);
    let value = HeaderValue::from_str(&cookie)
        .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Cookie header error"))?;
    let mut headers = HeaderMap::new();
    headers.insert(header::SET_COOKIE, value);
    Ok(headers)
}

pub async fn register(
    State(state): State<AppState>,
    meta: ClientMeta,
    SentJsonBody(body): SentJsonBody,
) -> Result<(StatusCode, HeaderMap, Json<SessionUser>), AppError> {
    let input = validate_register(&body).map_err(AppError::bad_request)?;
    let throttle =
        ThrottleService::new(&state.db, state.clock.as_ref(), &state.auth.session_secret);
    if let Some(retry_after) = throttle.consume_register(meta.raw_ip.as_deref()).await? {
        return Err(AppError::too_many_requests(
            retry_after,
            MSG_TOO_MANY_ATTEMPTS,
        ));
    }
    let now = state.clock.now();
    let user = create_user(&state.db, &state.auth.passwords, &input, now).await?;
    record_auth_event(&state.db, user.id, AuthEventKind::Login, now, &meta).await?;
    let headers = start_session_headers(&state.auth, &user.id.to_string(), now)?;
    Ok((StatusCode::CREATED, headers, Json(user)))
}

pub async fn login(
    State(state): State<AppState>,
    meta: ClientMeta,
    JsonBody(body): JsonBody,
) -> Result<(StatusCode, HeaderMap, Json<SessionUser>), AppError> {
    let input = validate_login(&body).map_err(AppError::bad_request)?;
    let throttle =
        ThrottleService::new(&state.db, state.clock.as_ref(), &state.auth.session_secret);
    if let Some(retry_after) = throttle
        .consume_login(&input.phone, meta.raw_ip.as_deref())
        .await?
    {
        return Err(AppError::too_many_requests(
            retry_after,
            MSG_TOO_MANY_ATTEMPTS,
        ));
    }
    let row: Option<LoginUserRow> = sqlx::query_as(
        r#"SELECT id::text, name, role, "consentVersion", "passwordHash",
                  "lockedAt" IS NOT NULL AS locked,
                  "deletedAt" IS NOT NULL AS deleted
           FROM "User"
           WHERE phone = $1"#,
    )
    .bind(&input.phone)
    .fetch_optional(&state.db)
    .await?;

    let stored_hash = row.as_ref().and_then(|u| u.password_hash.as_deref());
    let password_ok = state
        .auth
        .passwords
        .verify_or_dummy(stored_hash, &input.password)
        .await?;

    let Some(user) = row else {
        return Err(AppError::unauthorized(MSG_BAD_CREDENTIALS));
    };
    if user.deleted || !password_ok {
        return Err(AppError::unauthorized(MSG_BAD_CREDENTIALS));
    }
    if user.locked {
        return Err(AppError::forbidden(MSG_ACCOUNT_LOCKED));
    }
    throttle.login_succeeded(&input.phone).await?;
    let user_id = Uuid::parse_str(&user.id)
        .map_err(|err| AppError::Db(sqlx::Error::Decode(Box::new(err))))?;
    let now = state.clock.now();
    record_auth_event(&state.db, user_id, AuthEventKind::Login, now, &meta).await?;
    let headers = start_session_headers(&state.auth, &user.id, now)?;
    let session_user = compute_session_user(
        user_id,
        user.name,
        user.role,
        user.consent_version.as_deref(),
    );
    Ok((StatusCode::OK, headers, Json(session_user)))
}

pub async fn logout(
    State(state): State<AppState>,
    meta: ClientMeta,
    request_headers: HeaderMap,
) -> (StatusCode, HeaderMap) {
    let now = state.clock.now();
    if let Ok(now_ms) = i64::try_from(to_unix_ms(now))
        && let Some(cookie) = cookie_value_from_headers(&request_headers, SESSION_COOKIE)
        && let Some(claims) = read_session(&state.auth.session_secret, Some(&cookie), now_ms)
        && let Ok(user_id) = Uuid::parse_str(&claims.user_id)
        && let Err(err) =
            record_logout_if_valid(&state.db, user_id, claims.issued_at_ms, now, &meta).await
    {
        eprintln!("AuthEvent logout insert failed: {err:?}");
    }
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_static(clear_session_cookie()),
    );
    (StatusCode::NO_CONTENT, headers)
}

pub async fn me(user: AuthUser) -> Json<SessionUser> {
    Json(user.to_session_user())
}

pub async fn consent(
    RoleGuard(user, _): RoleGuard<OwnerUserStaff>,
    State(state): State<AppState>,
    JsonBody(body): JsonBody,
) -> Result<Json<SessionUser>, AppError> {
    validate_consent(&body).map_err(AppError::bad_request)?;
    let now_ms = i64::try_from(to_unix_ms(state.clock.now()))
        .map_err(|_| AppError::bad_request(MSG_INVALID))?;
    let user_id_str = user.id.to_string();

    sqlx::query(
        r#"UPDATE "User"
           SET "consentAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3),
               "consentVersion" = $3
           WHERE id = $1::text::uuid
             AND "lockedAt" IS NULL
             AND "deletedAt" IS NULL
             AND ("consentVersion" IS NULL OR "consentVersion" <> $3)"#,
    )
    .bind(&user_id_str)
    .bind(now_ms)
    .bind(LEGAL_DOCS_VERSION)
    .execute(&state.db)
    .await?;

    let reloaded: Option<ConsentUserRow> = sqlx::query_as(
        r#"SELECT id::text, name, role, "consentVersion"
           FROM "User"
           WHERE id = $1::text::uuid AND "lockedAt" IS NULL AND "deletedAt" IS NULL"#,
    )
    .bind(&user_id_str)
    .fetch_optional(&state.db)
    .await?;

    let reloaded = reloaded.ok_or_else(|| AppError::unauthorized(MSG_UNAUTHORIZED))?;
    let id = Uuid::parse_str(&reloaded.id)
        .map_err(|err| AppError::Db(sqlx::Error::Decode(Box::new(err))))?;
    Ok(Json(compute_session_user(
        id,
        reloaded.name,
        reloaded.role,
        reloaded.consent_version.as_deref(),
    )))
}
