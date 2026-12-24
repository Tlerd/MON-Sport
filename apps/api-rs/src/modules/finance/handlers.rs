use axum::Json;
use axum::Router;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::routing::get;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{OwnerOnly, RoleGuard};
use crate::shared::convert::path_uuid;
use crate::shared::finance::{FinancialDashboardView, parse_financial_query};
use crate::shared::messages::MSG_FINANCE_QUERY;

use super::service;

pub async fn get_financials(
    RoleGuard(user, _): RoleGuard<OwnerOnly>,
    State(state): State<AppState>,
    Path(raw_id): Path<String>,
    query: Result<Query<Vec<(String, String)>>, QueryRejection>,
) -> Result<Json<FinancialDashboardView>, AppError> {
    let venue_id = path_uuid(&raw_id)?;
    let Query(pairs) = query.map_err(|_| AppError::bad_request(MSG_FINANCE_QUERY))?;
    let parsed =
        parse_financial_query(&pairs).ok_or_else(|| AppError::bad_request(MSG_FINANCE_QUERY))?;
    let view =
        service::get_dashboard(&state.db, state.clock.as_ref(), user.id, venue_id, &parsed).await?;
    Ok(Json(view))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/api/owner/venues/{id}/financials", get(get_financials))
}
