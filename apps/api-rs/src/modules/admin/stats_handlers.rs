use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::auth::{AdminOnly, RoleGuard};
use crate::shared::admin_views::AdminStatsView;
use crate::shared::booking_time::is_real_date;
use crate::shared::messages::MSG_STATS_QUERY;

use super::stats_service;

const MIN_DATE: &str = "2000-01-01";
const MAX_DATE: &str = "2999-12-31";

fn stats_date(pairs: &[(String, String)]) -> Option<Option<String>> {
    let mut found: Option<&str> = None;
    for (key, value) in pairs {
        if key == "date" {
            if found.is_some() {
                return None;
            }
            found = Some(value);
        }
    }
    match found {
        None => Some(None),
        Some(date) if is_real_date(date) && (MIN_DATE..=MAX_DATE).contains(&date) => {
            Some(Some(date.to_owned()))
        }
        Some(_) => None,
    }
}

pub async fn get_stats(
    RoleGuard(_, _): RoleGuard<AdminOnly>,
    State(state): State<AppState>,
    query: Result<Query<Vec<(String, String)>>, QueryRejection>,
) -> Result<Json<AdminStatsView>, AppError> {
    let Query(pairs) = query.map_err(|_| AppError::bad_request(MSG_STATS_QUERY))?;
    let date = stats_date(&pairs).ok_or_else(|| AppError::bad_request(MSG_STATS_QUERY))?;
    let view = stats_service::build(&state.db, state.clock.now(), date).await?;
    Ok(Json(view))
}
