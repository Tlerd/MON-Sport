use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use sqlx::PgPool;

use crate::modules::database::Clock;
use crate::modules::health;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub health_pool: PgPool,
    pub clock: Arc<dyn Clock>,
}

pub fn api_router() -> Router<AppState> {
    Router::new().route("/api/health", get(health::get))
}

pub fn build_router(state: AppState) -> Router {
    api_router().with_state(state)
}
