use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{RoleGuard, SentJsonBody, UserOnly};
use crate::shared::booking_input::validate_create_booking;
use crate::shared::booking_views::{BookingView, MyBookingView};
use crate::shared::convert::path_uuid;

use super::{cancel, service};

pub async fn create(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
    SentJsonBody(body): SentJsonBody,
) -> Result<(StatusCode, Json<BookingView>), AppError> {
    let input = validate_create_booking(&body).map_err(AppError::bad_request)?;
    let view = service::request(&state, user.id, &input).await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn mine(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
) -> Result<Json<Vec<MyBookingView>>, AppError> {
    Ok(Json(service::mine(&state, user.id).await?))
}

pub async fn cancel_own(
    RoleGuard(user, _): RoleGuard<UserOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
) -> Result<Json<MyBookingView>, AppError> {
    let id = path_uuid(&raw_id)?;
    Ok(Json(cancel::cancel_own(&state, user.id, id).await?))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/bookings", post(create))
        .route("/api/bookings/mine", get(mine))
        .route("/api/bookings/{id}/cancel", post(cancel_own))
}
