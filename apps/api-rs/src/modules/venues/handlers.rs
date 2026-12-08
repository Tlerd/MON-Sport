use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::shared::availability::{Availability, is_valid_nestjs_uuid, parse_availability_query};
use crate::shared::booking::VenueView;
use crate::shared::messages::MSG_INVALID;

use super::{availability_service, venues_service};

pub async fn list_venues(State(state): State<AppState>) -> Result<Json<Vec<VenueView>>, AppError> {
    let venues = venues_service::list_venues(&state.db).await?;
    Ok(Json(venues))
}

pub async fn get_availability(
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    query: Result<Query<Vec<(String, String)>>, QueryRejection>,
) -> Result<Json<Availability>, AppError> {
    if !is_valid_nestjs_uuid(&raw_id) {
        return Err(AppError::bad_request(MSG_INVALID));
    }
    let court_id = Uuid::parse_str(&raw_id).map_err(|_| AppError::bad_request(MSG_INVALID))?;
    let Query(pairs) = query.map_err(|_| AppError::bad_request(MSG_INVALID))?;
    let date =
        parse_availability_query(&pairs).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let availability =
        availability_service::get_availability(&state.db, state.clock.as_ref(), court_id, &date)
            .await?;
    Ok(Json(availability))
}
