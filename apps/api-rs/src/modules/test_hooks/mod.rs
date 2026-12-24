use std::sync::Arc;
use std::sync::Mutex;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use time::serde::rfc3339;
use time::{OffsetDateTime, UtcOffset};

mod google;
mod otp;

use super::database::Clock;
use super::matches::lobby::{Lobby, LobbyCaps};
use super::oauth::fetcher::ClientMetadataFetcher;
use crate::app::AppState;

#[derive(Default)]
pub struct TestClock {
    at: Mutex<Option<OffsetDateTime>>,
}

impl TestClock {
    pub fn set(&self, value: Option<OffsetDateTime>) {
        if let Ok(mut guard) = self.at.lock() {
            *guard = value.map(|dt| dt.to_offset(UtcOffset::UTC));
        }
    }
}

impl Clock for TestClock {
    fn now(&self) -> OffsetDateTime {
        match self.at.lock() {
            Ok(guard) => guard.unwrap_or_else(OffsetDateTime::now_utc),
            Err(_) => OffsetDateTime::now_utc(),
        }
    }
}

#[derive(Deserialize)]
pub struct ClockBody {
    #[serde(default, with = "rfc3339::option")]
    pub at: Option<OffsetDateTime>,
}

pub async fn set_clock(
    State(clock): State<Arc<TestClock>>,
    Json(body): Json<ClockBody>,
) -> StatusCode {
    clock.set(body.at);
    StatusCode::NO_CONTENT
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyCapsBody {
    pub total: Option<usize>,
    pub per_ip: Option<usize>,
}

pub async fn set_lobby_caps(
    State(lobby): State<Lobby>,
    Json(body): Json<LobbyCapsBody>,
) -> StatusCode {
    let caps = LobbyCaps::default();
    lobby.set_caps(LobbyCaps {
        total: body.total.unwrap_or(caps.total),
        per_ip: body.per_ip.unwrap_or(caps.per_ip),
    });
    StatusCode::NO_CONTENT
}

#[derive(Deserialize)]
pub struct CimdBody {
    pub origin: Option<String>,
}

pub async fn set_cimd(
    State(fetcher): State<ClientMetadataFetcher>,
    Json(body): Json<CimdBody>,
) -> StatusCode {
    fetcher.set_test_origin(body.origin);
    StatusCode::NO_CONTENT
}

pub fn router(
    clock: Arc<TestClock>,
    lobby: Lobby,
    fetcher: ClientMetadataFetcher,
) -> Router<AppState> {
    Router::new()
        .merge(otp::router())
        .merge(google::router())
        .route("/api/__test/clock", post(set_clock).with_state(clock))
        .route("/api/__test/cimd", post(set_cimd).with_state(fetcher))
        .route(
            "/api/__test/lobby-caps",
            post(set_lobby_caps).with_state(lobby),
        )
}
