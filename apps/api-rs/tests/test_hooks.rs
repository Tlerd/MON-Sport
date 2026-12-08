#![cfg(feature = "test-hooks")]

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{TimeZone, Utc};
use monsport_api::app::{AppState, api_router};
use monsport_api::modules::database::{Clock, health_pool, main_pool};
use monsport_api::modules::test_hooks::{TestClock, router};
use tower::ServiceExt;

const URL: &str = "postgresql://monsport:monsport@127.0.0.1:1/none";

fn app(clock: Arc<TestClock>) -> axum::Router {
    let state = AppState {
        db: main_pool(URL, 1).expect("pool"),
        health_pool: health_pool(URL, 1).expect("pool"),
        clock: clock.clone(),
    };
    api_router().merge(router(clock)).with_state(state)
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
    let fixed = Utc
        .with_ymd_and_hms(2026, 12, 8, 3, 0, 0)
        .single()
        .expect("date");

    let set = router
        .clone()
        .oneshot(post(r#"{"at":"2026-12-08T03:00:00Z"}"#))
        .await
        .expect("response");
    assert_eq!(set.status(), StatusCode::NO_CONTENT);
    assert_eq!(clock.now(), fixed);

    let reset = router
        .oneshot(post(r#"{"at":null}"#))
        .await
        .expect("response");
    assert_eq!(reset.status(), StatusCode::NO_CONTENT);
    assert_ne!(clock.now(), fixed);
}
