pub mod cancel;
pub mod decide;
pub mod expiry;
pub mod handlers;
pub mod owner_handlers;
pub mod owner_service;
pub mod recurring;
pub mod rows;
pub mod service;
pub mod store;

use axum::Router;

use crate::app::AppState;

pub fn router() -> Router<AppState> {
    handlers::router().merge(owner_handlers::router())
}
