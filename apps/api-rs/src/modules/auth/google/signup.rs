use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use serde_json::{Value, json};

use super::cookies::{self, Payload, PendingPayload, VerifyPayload};
use super::store::{self, Account, NewAccount};
use super::{Enabled, OtpEnabled, now_ms, otp_required, session_cookie, set_cookies};
use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{
    AuthEventKind, ClientIp, ClientMeta, SentJsonBody, ThrottleService, record_auth_event,
};
use crate::modules::database::is_unique_violation;
use crate::modules::otp::OtpService;
use crate::shared::booking::SessionUser;
use crate::shared::convert::db_uuid;
use crate::shared::google_auth::{
    OtpRequest, validate_complete, validate_otp_request, validate_verify_code,
};
use crate::shared::messages::{
    MSG_ACCOUNT_LOCKED, MSG_GOOGLE_SIGNUP_BROKEN, MSG_GOOGLE_SIGNUP_MISSING,
    MSG_GOOGLE_VERIFY_BROKEN, MSG_GOOGLE_VERIFY_MISSING, MSG_PHONE_EXISTS_GOOGLE, MSG_PHONE_TAKEN,
};

const SIGNUP: &str = "google_signup";
const VERIFY: &str = "google_verify";

fn cookie<T: Payload>(state: &AppState, headers: &HeaderMap) -> Result<Option<T>, AppError> {
    let secret = &state.auth.session_secret;
    Ok(cookies::read::<T>(secret, headers, now_ms(state)?))
}

fn throttle(state: &AppState) -> ThrottleService<'_> {
    ThrottleService::new(&state.db, state.clock.as_ref(), &state.auth.session_secret)
}

fn refuse(retry_after: Option<i64>) -> Result<(), AppError> {
    match retry_after {
        Some(seconds) => Err(AppError::otp_throttled(seconds)),
        None => Ok(()),
    }
}

fn locked() -> AppError {
    AppError::forbidden(MSG_ACCOUNT_LOCKED)
}

async fn verifiable(state: &AppState, verify: &VerifyPayload) -> Result<Account, AppError> {
    Account::by_id(&state.db, &verify.user_id)
        .await?
        .filter(|account| account.google_sub.as_deref() == Some(verify.sub.as_str()))
        .filter(|account| !account.locked && !account.deleted)
        .ok_or_else(locked)
}

pub(super) async fn pending(
    Enabled(_): Enabled,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let pending = cookie::<PendingPayload>(&state, &headers)?
        .ok_or_else(|| AppError::plain(StatusCode::NOT_FOUND, "Not Found"))?;
    Ok(Json(json!({
        "name": pending.name,
        "email": pending.email,
        "otpRequired": otp_required(&state),
    })))
}

pub(super) async fn otp(
    Enabled(_): Enabled,
    OtpEnabled: OtpEnabled,
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    SentJsonBody(body): SentJsonBody,
) -> Result<Json<Value>, AppError> {
    let input = validate_otp_request(&body).map_err(AppError::bad_request)?;
    let service = OtpService::from_state(&state);
    let resend_after = match input {
        OtpRequest::Signup { phone } => {
            let pending = cookie::<PendingPayload>(&state, &headers)?
                .ok_or_else(|| AppError::bad_request(MSG_GOOGLE_SIGNUP_MISSING))?;
            refuse(
                throttle(&state)
                    .consume_otp_request(ip.as_deref(), &pending.sub)
                    .await?,
            )?;
            if store::phone_taken(&state.db, &phone).await? {
                return Err(AppError::conflict_nestjs(MSG_PHONE_EXISTS_GOOGLE));
            }
            service.issue(&phone, SIGNUP).await?
        }
        OtpRequest::Verify => {
            let verify = cookie::<VerifyPayload>(&state, &headers)?
                .ok_or_else(|| AppError::bad_request(MSG_GOOGLE_VERIFY_MISSING))?;
            refuse(
                throttle(&state)
                    .consume_otp_request(ip.as_deref(), &verify.sub)
                    .await?,
            )?;
            let account = verifiable(&state, &verify).await?;
            service.issue(&account.phone, VERIFY).await?
        }
    };
    Ok(Json(json!({ "resendAfter": resend_after })))
}

pub(super) async fn complete(
    Enabled(_): Enabled,
    State(state): State<AppState>,
    meta: ClientMeta,
    headers: HeaderMap,
    SentJsonBody(body): SentJsonBody,
) -> Result<(StatusCode, HeaderMap, Json<SessionUser>), AppError> {
    let now_dt = state.clock.now();
    let now = now_ms(&state)?;
    let pending = cookie::<PendingPayload>(&state, &headers)?
        .ok_or_else(|| AppError::bad_request(MSG_GOOGLE_SIGNUP_BROKEN))?;
    let need_otp = otp_required(&state);
    let input = validate_complete(&body, need_otp).map_err(AppError::bad_request)?;
    let limits = throttle(&state);
    let ip = meta.raw_ip.as_deref();
    if need_otp {
        refuse(limits.otp_request_blocked(ip, &pending.sub).await?)?;
    }
    refuse(limits.consume_google_complete(ip, &pending.sub).await?)?;
    if store::phone_taken(&state.db, &input.phone).await? {
        if need_otp {
            refuse(limits.consume_otp_request(ip, &pending.sub).await?)?;
        }
        return Err(AppError::conflict_nestjs(MSG_PHONE_EXISTS_GOOGLE));
    }

    let service = OtpService::from_state(&state);
    let hash = match input.code.as_deref() {
        Some(code) => Some(service.verify_code(&input.phone, SIGNUP, code).await?),
        None => None,
    };
    let mut tx = state.db.begin().await?;
    if let Some(hash) = hash.as_deref() {
        service
            .delete_code(&mut tx, &input.phone, SIGNUP, hash)
            .await?;
    }
    let account = NewAccount {
        name: &input.name,
        phone: &input.phone,
        google_sub: &pending.sub,
        email: pending.email.as_deref(),
        phone_verified: need_otp,
        now_ms: now,
    };
    let user = match account.insert(&mut tx).await {
        Ok(user) => user,
        Err(error) if is_unique_violation(&error) => {
            return Err(AppError::conflict_nestjs(MSG_PHONE_TAKEN));
        }
        Err(error) => return Err(AppError::Db(error)),
    };
    record_auth_event(&mut *tx, user.id, AuthEventKind::Login, now_dt, &meta).await?;
    tx.commit().await?;

    let set = [
        cookies::clear::<PendingPayload>(),
        session_cookie(&state, &user.id.to_string())?,
    ];
    Ok((StatusCode::CREATED, set_cookies(&set)?, Json(user)))
}

pub(super) async fn verify(
    Enabled(_): Enabled,
    OtpEnabled: OtpEnabled,
    State(state): State<AppState>,
    meta: ClientMeta,
    headers: HeaderMap,
    SentJsonBody(body): SentJsonBody,
) -> Result<(HeaderMap, Json<SessionUser>), AppError> {
    let now_dt = state.clock.now();
    let now = now_ms(&state)?;
    let verify = cookie::<VerifyPayload>(&state, &headers)?
        .ok_or_else(|| AppError::bad_request(MSG_GOOGLE_VERIFY_BROKEN))?;
    let code = validate_verify_code(&body).map_err(AppError::bad_request)?;
    let account = verifiable(&state, &verify).await?;

    let service = OtpService::from_state(&state);
    let hash = service.verify_code(&account.phone, VERIFY, &code).await?;
    let mut tx = state.db.begin().await?;
    service
        .delete_code(&mut tx, &account.phone, VERIFY, &hash)
        .await?;
    let updated = Account::mark_verified(&mut tx, &verify.user_id, &verify.sub, now)
        .await?
        .ok_or_else(locked)?;
    let user = updated.session_user()?;
    record_auth_event(
        &mut *tx,
        db_uuid(&updated.id)?,
        AuthEventKind::Login,
        now_dt,
        &meta,
    )
    .await?;
    tx.commit().await?;

    let set = [
        cookies::clear::<VerifyPayload>(),
        session_cookie(&state, &updated.id)?,
    ];
    Ok((set_cookies(&set)?, Json(user)))
}
