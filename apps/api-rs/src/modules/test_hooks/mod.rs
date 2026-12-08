use std::sync::Arc;
use std::sync::Mutex;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::database::Clock;
use crate::app::AppState;

#[derive(Default)]
pub struct TestClock {
    at: Mutex<Option<DateTime<Utc>>>,
}

impl TestClock {
    pub fn set(&self, value: Option<DateTime<Utc>>) {
        if let Ok(mut guard) = self.at.lock() {
            *guard = value;
        }
    }
}

impl Clock for TestClock {
    fn now(&self) -> DateTime<Utc> {
        match self.at.lock() {
            Ok(guard) => guard.unwrap_or_else(Utc::now),
            Err(_) => Utc::now(),
        }
    }
}

#[derive(Deserialize)]
pub struct ClockBody {
    pub at: Option<DateTime<Utc>>,
}

pub async fn set_clock(
    State(clock): State<Arc<TestClock>>,
    Json(body): Json<ClockBody>,
) -> StatusCode {
    clock.set(body.at);
    StatusCode::NO_CONTENT
}

pub fn router(clock: Arc<TestClock>) -> Router<AppState> {
    Router::new().route("/api/__test/clock", post(set_clock).with_state(clock))
}
