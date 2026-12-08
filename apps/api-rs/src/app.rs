use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use sqlx::PgPool;

use crate::modules::database::Clock;
use crate::modules::{health, venues};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub health_pool: PgPool,
    pub clock: Arc<dyn Clock>,
}

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(health::get))
        .route("/api/venues", get(venues::list_venues))
        .route(
            "/api/courts/{id}/availability",
            get(venues::get_availability),
        )
}

pub fn build_router(state: AppState) -> Router {
    api_router().with_state(state)
}
