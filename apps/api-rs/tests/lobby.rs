mod common;

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{DB_LOCK, TestResult, db_url};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router};
use monsport_api::modules::database::{SystemClock, health_pool, main_pool};
use monsport_api::modules::matches::lobby::{Lobby, LobbyCaps};
use std::sync::Arc;
use tower::ServiceExt;

const OPEN: &str = "\nevent: ping\nid: 1\nretry: 3000\ndata: \n\n";
const FULL: &str = "\nevent: ping\nid: 1\nretry: 30000\ndata: \n\n";

fn app(lobby: &Lobby) -> TestResult<axum::Router> {
    let url = db_url();
    let mut state = AppState::new(
        main_pool(&url, 1)?,
        health_pool(&url, 1)?,
        Arc::new(SystemClock),
    );
    state.lobby = lobby.clone();
    Ok(build_router(state))
}

async fn open(app: &axum::Router, ip: &str) -> TestResult<(Body, String)> {
    let request = Request::get("/api/matches/stream")
        .header("x-forwarded-for", ip)
        .body(Body::empty())?;
    let response = app.clone().oneshot(request).await?;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/event-stream"
    );
    let mut body = response.into_body();
    let first = chunk(&mut body).await?;
    Ok((body, first))
}

async fn chunk(body: &mut Body) -> TestResult<String> {
    let frame = body.frame().await.ok_or("stream ended")??;
    let data = frame.into_data().map_err(|_| "no data")?;
    Ok(String::from_utf8(data.to_vec())?)
}

#[tokio::test]
async fn ac_13_a_stream_past_the_caps_gets_one_slow_retry_and_ends() -> TestResult {
    let lobby = Lobby::new(LobbyCaps {
        total: 3,
        per_ip: 2,
    });
    let app = app(&lobby)?;
    let (a1, first) = open(&app, "203.0.113.10").await?;
    assert_eq!(first, OPEN);
    let _a2 = open(&app, "::ffff:203.0.113.10").await?;
    let (mut refused, text) = open(&app, "203.0.113.10").await?;
    assert_eq!(text, FULL);
    assert!(refused.frame().await.is_none());
    let (_b1, text) = open(&app, "203.0.113.11").await?;
    assert_eq!(text, OPEN);
    assert_eq!(open(&app, "203.0.113.12").await?.1, FULL);
    drop(a1);
    assert_eq!(open(&app, "203.0.113.10").await?.1, OPEN);
    Ok(())
}

#[tokio::test]
async fn ac_14_the_caps_default_to_40_and_4() {
    for raw in [
        None,
        Some(""),
        Some("abc"),
        Some("0"),
        Some("-3"),
        Some("1.5"),
    ] {
        let caps = LobbyCaps::from_lookup(|_| raw.map(str::to_owned));
        assert_eq!(
            caps,
            LobbyCaps {
                total: 40,
                per_ip: 4
            },
            "{raw:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn ac_15_an_open_stream_pings_every_25_seconds_and_ends_on_shutdown() -> TestResult {
    let lobby = Lobby::default();
    let app = app(&lobby)?;
    let (mut body, _) = open(&app, "198.51.100.1").await?;
    let start = tokio::time::Instant::now();
    assert_eq!(chunk(&mut body).await?, "event: ping\nid: 2\ndata: \n\n");
    assert_eq!(chunk(&mut body).await?, "event: ping\nid: 3\ndata: \n\n");
    assert_eq!(start.elapsed().as_secs(), 50);
    lobby.close();
    assert!(body.frame().await.is_none());
    Ok(())
}

#[tokio::test]
async fn ac_16_a_notify_on_the_lobby_channel_reaches_an_open_stream() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let lobby = Lobby::default();
    let listener = lobby.listen(db_url());
    let app = app(&lobby)?;
    let (mut body, _) = open(&app, "198.51.100.2").await?;
    let pool = main_pool(&db_url(), 1)?;
    let mut received = None;
    for _ in 0..50 {
        sqlx::query("SELECT pg_notify('lobby', 'abc')")
            .execute(&pool)
            .await?;
        let wait = Duration::from_millis(100);
        if let Ok(text) = tokio::time::timeout(wait, chunk(&mut body)).await {
            received = Some(text?);
            break;
        }
    }
    listener.abort();
    assert_eq!(
        received.as_deref(),
        Some("event: match\nid: 2\ndata: {\"id\":\"abc\"}\n\n")
    );
    Ok(())
}
