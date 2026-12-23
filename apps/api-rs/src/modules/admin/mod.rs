pub mod accounts_db;
pub mod accounts_handlers;
pub mod db_errors;
pub mod staff_cascade;
pub mod stats_handlers;
pub mod stats_queries;
pub mod stats_service;
pub mod venues_db;
pub mod venues_handlers;

use axum::Router;

use crate::app::AppState;

pub fn router() -> Router<AppState> {
    accounts_handlers::router().merge(venues_handlers::router())
}
