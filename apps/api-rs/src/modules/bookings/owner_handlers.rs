use axum::Json;
use axum::Router;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{OwnerOnly, OwnerOrStaff, RoleGuard, SentJsonBody};
use crate::modules::venues::owner_service::scope_of;
use crate::shared::booking::BookingStatus;
use crate::shared::booking_input::{
    validate_paid_at_venue, validate_phone_booking, validate_recurring_booking,
};
use crate::shared::booking_views::{
    BookingView, OwnerBookingView, PaidAtVenueResponse, RecurringPhoneBookingResponse,
};
use crate::shared::convert::path_uuid;
use crate::shared::messages::{MSG_BAD_PIPE_UUID, MSG_BAD_STATUS};

use super::decide::Decision;
use super::{cancel, decide, owner_service, recurring};

type ListQuery = Result<Query<Vec<(String, String)>>, QueryRejection>;

fn status_of(query: ListQuery) -> Option<BookingStatus> {
    let Query(pairs) = query.ok()?;
    let mut values = pairs.iter().filter(|(key, _)| key == "status");
    match (values.next(), values.next()) {
        (None, _) => Some(BookingStatus::Pending),
        (Some((_, value)), None) => BookingStatus::parse(value),
        _ => None,
    }
}

fn pipe_uuid(raw: &str) -> Result<Uuid, AppError> {
    path_uuid(raw).map_err(|_| AppError::bad_request(MSG_BAD_PIPE_UUID))
}

pub async fn list(
    RoleGuard(user, _): RoleGuard<OwnerOrStaff>,
    State(state): State<AppState>,
    query: ListQuery,
) -> Result<Json<Vec<OwnerBookingView>>, AppError> {
    let status = status_of(query).ok_or_else(|| AppError::bad_request(MSG_BAD_STATUS))?;
    let scope = scope_of(&user)?;
    Ok(Json(owner_service::for_owner(&state, scope, status).await?))
}

pub async fn enter(
    RoleGuard(user, _): RoleGuard<OwnerOrStaff>,
    State(state): State<AppState>,
    SentJsonBody(body): SentJsonBody,
) -> Result<(StatusCode, Json<OwnerBookingView>), AppError> {
    let input = validate_phone_booking(&body).map_err(AppError::bad_request)?;
    let scope = scope_of(&user)?;
    let view = owner_service::enter_phone_booking(&state, scope, user.id, &input).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn enter_recurring(
    RoleGuard(user, _): RoleGuard<OwnerOrStaff>,
    State(state): State<AppState>,
    SentJsonBody(body): SentJsonBody,
) -> Result<(StatusCode, Json<RecurringPhoneBookingResponse>), AppError> {
    let input = validate_recurring_booking(&body).map_err(AppError::bad_request)?;
    let scope = scope_of(&user)?;
    let view = recurring::enter_recurring(&state, scope, user.id, &input).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn confirm(
    RoleGuard(user, _): RoleGuard<OwnerOrStaff>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<BookingView>, AppError> {
    let id = pipe_uuid(&raw_id)?;
    let scope = scope_of(&user)?;
    Ok(Json(
        decide::decide(&state, scope, id, Decision::Confirmed).await?,
    ))
}

pub async fn reject(
    RoleGuard(user, _): RoleGuard<OwnerOrStaff>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<BookingView>, AppError> {
    let id = pipe_uuid(&raw_id)?;
    let scope = scope_of(&user)?;
    Ok(Json(
        decide::decide(&state, scope, id, Decision::Rejected).await?,
    ))
}

pub async fn cancel_as_owner(
    RoleGuard(user, _): RoleGuard<OwnerOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<BookingView>, AppError> {
    let id = path_uuid(&raw_id)?;
    Ok(Json(cancel::cancel_as_owner(&state, user.id, id).await?))
}

pub async fn mark_paid(
    RoleGuard(user, _): RoleGuard<OwnerOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    SentJsonBody(body): SentJsonBody,
) -> Result<Json<PaidAtVenueResponse>, AppError> {
    path_uuid(&raw_id)?;
    let paid = validate_paid_at_venue(&body).map_err(AppError::bad_request)?;
    Ok(Json(
        decide::mark_paid_at_venue(&state, user.id, &raw_id, paid).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/owner/bookings", get(list).post(enter))
        .route("/api/owner/bookings/recurring", post(enter_recurring))
        .route("/api/owner/bookings/{id}/confirm", post(confirm))
        .route("/api/owner/bookings/{id}/reject", post(reject))
        .route("/api/owner/bookings/{id}/cancel", post(cancel_as_owner))
        .route("/api/owner/bookings/{id}/paid", patch(mark_paid))
}
