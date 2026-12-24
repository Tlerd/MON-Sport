use std::convert::Infallible;
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use futures_util::stream;
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{Instant, Interval, interval_at};

use crate::app::AppState;
use crate::modules::auth::ClientIp;

use super::lobby::Seat;

const PING_INTERVAL: Duration = Duration::from_secs(25);
const HELLO: &str = "\nevent: ping\nid: 1\nretry: 3000\ndata: \n\n";
const FULL: &str = "\nevent: ping\nid: 1\nretry: 30000\ndata: \n\n";

struct Feed {
    seat: Seat,
    pings: Interval,
    last_id: u64,
}

enum Phase {
    Greet(Option<Seat>),
    Follow(Box<Feed>),
    Done,
}

impl Feed {
    async fn next(&mut self) -> Option<String> {
        let id = self.last_id + 1;
        let chunk = loop {
            tokio::select! {
                _ = self.seat.closing.wait_for(|closing| *closing) => return None,
                received = self.seat.events.recv() => match received {
                    Ok(match_id) => {
                        let data = json!({ "id": match_id });
                        break format!("event: match\nid: {id}\ndata: {data}\n\n");
                    }
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return None,
                },
                _ = self.pings.tick() => break format!("event: ping\nid: {id}\ndata: \n\n"),
            }
        };
        self.last_id = id;
        Some(chunk)
    }
}

async fn step(phase: Phase) -> Option<(Result<String, Infallible>, Phase)> {
    match phase {
        Phase::Greet(None) => Some((Ok(FULL.to_owned()), Phase::Done)),
        Phase::Greet(Some(seat)) => {
            let feed = Feed {
                seat,
                pings: interval_at(Instant::now() + PING_INTERVAL, PING_INTERVAL),
                last_id: 1,
            };
            Some((Ok(HELLO.to_owned()), Phase::Follow(Box::new(feed))))
        }
        Phase::Follow(mut feed) => {
            let chunk = feed.next().await?;
            Some((Ok(chunk), Phase::Follow(feed)))
        }
        Phase::Done => None,
    }
}

pub async fn stream(ClientIp(ip): ClientIp, State(state): State<AppState>) -> Response {
    let seat = state.lobby.join(ip.as_deref());
    (
        [
            (header::CONTENT_TYPE, "text/event-stream"),
            (header::CONNECTION, "keep-alive"),
            (
                header::CACHE_CONTROL,
                "private, no-cache, no-store, must-revalidate, max-age=0, no-transform",
            ),
            (header::PRAGMA, "no-cache"),
            (header::EXPIRES, "0"),
            (header::HeaderName::from_static("x-accel-buffering"), "no"),
        ],
        Body::from_stream(stream::unfold(Phase::Greet(seat), step)),
    )
        .into_response()
}
