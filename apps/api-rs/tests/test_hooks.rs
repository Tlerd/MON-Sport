#![cfg(feature = "test-hooks")]

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use monsport_api::app::{AppState, AuthState, api_router};
use monsport_api::modules::database::{Clock, health_pool, main_pool};
use monsport_api::modules::matches::lobby::Lobby;
use monsport_api::modules::test_hooks::{TestClock, router};
use time::UtcOffset;
use time::macros::datetime;
use tower::ServiceExt;

const URL: &str = "postgresql://monsport:monsport@127.0.0.1:1/none";

fn app(clock: Arc<TestClock>) -> axum::Router {
    let state = AppState {
        db: main_pool(URL, 1).expect("pool"),
        health_pool: health_pool(URL, 1).expect("pool"),
        clock: clock.clone(),
        auth: AuthState::default(),
        lobby: Lobby::default(),
        vapid: None,
        oauth: Default::default(),
        otp: Default::default(),
        google: Default::default(),
    };
    let lobby = state.lobby.clone();
    let fetcher = state.oauth.fetcher.clone();
    api_router()
        .merge(router(clock, lobby, fetcher))
        .with_state(state)
}

fn post(body: &str) -> Request<Body> {
    Request::post("/api/__test/clock")
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .expect("request")
}

#[tokio::test]
async fn ac_4_test_hook_sets_and_resets_the_clock() {
    let clock = Arc::new(TestClock::default());
    let router = app(clock.clone());
    let fixed = datetime!(2026-12-08 03:00:00 UTC);

    let set = router
        .clone()
        .oneshot(post(r#"{"at":"2026-12-08T03:00:00Z"}"#))
        .await
        .expect("response");
    assert_eq!(set.status(), StatusCode::NO_CONTENT);
    assert_eq!(clock.now(), fixed);

    let reset = router
        .clone()
        .oneshot(post(r#"{"at":null}"#))
        .await
        .expect("response");
    assert_eq!(reset.status(), StatusCode::NO_CONTENT);
    assert_ne!(clock.now(), fixed);

    let plus_seven = router
        .clone()
        .oneshot(post(r#"{"at":"2026-12-08T10:00:00+07:00"}"#))
        .await
        .expect("response");
    assert_eq!(plus_seven.status(), StatusCode::NO_CONTENT);
    let now = clock.now();
    assert_eq!(now.offset(), UtcOffset::UTC);
    assert_eq!(now, fixed);

    let empty = router.oneshot(post("{}")).await.expect("response");
    assert_eq!(empty.status(), StatusCode::NO_CONTENT);
    assert_ne!(clock.now(), fixed);
}
