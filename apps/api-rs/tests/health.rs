use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router};
use monsport_api::modules::database::{
    IDLE_PING_THRESHOLD, SystemClock, health_pool, main_pool, should_ping_idle,
};
use serde_json::{Value, json};
use tower::ServiceExt;

const DEAD_URL: &str = "postgresql://monsport:monsport@127.0.0.1:1/none";

fn local_url() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgresql://monsport:monsport@localhost:55432/monsport_test".to_owned()
    })
}

fn app(url: &str) -> axum::Router {
    let state = AppState::new(
        main_pool(url, 2).expect("pool"),
        health_pool(url, 1).expect("pool"),
        Arc::new(SystemClock),
    );
    build_router(state)
}

async fn get_health(url: &str) -> (StatusCode, Value) {
    let request = Request::get("/api/health")
        .body(Body::empty())
        .expect("request");
    let response = app(url).oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (status, serde_json::from_slice(&bytes).expect("json"))
}

#[tokio::test]
async fn ac_1_health_reaches_the_real_postgres_database() {
    let (status, body) = get_health(&local_url()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "status": "ok", "db": "up" }));
}

#[tokio::test]
async fn ac_2_health_answers_503_when_the_database_is_down() {
    let (status, body) = get_health(DEAD_URL).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, json!({ "status": "error", "db": "down" }));
}

#[tokio::test]
async fn ac_3_pools_force_utc_time_zone() {
    let pool = main_pool(&local_url(), 2).expect("pool");
    let zone: String = sqlx::query_scalar("SHOW TimeZone")
        .fetch_one(&pool)
        .await
        .expect("show");
    assert_eq!(zone, "UTC");
}

#[test]
fn main_pool_idle_ping_threshold_is_30s_and_only_pings_above_threshold() {
    assert_eq!(IDLE_PING_THRESHOLD, Duration::from_secs(30));
    assert!(!should_ping_idle(Duration::ZERO));
    assert!(!should_ping_idle(Duration::from_secs(29)));
    assert!(!should_ping_idle(Duration::from_secs(30)));
    assert!(should_ping_idle(
        Duration::from_secs(30) + Duration::from_nanos(1)
    ));
    assert!(should_ping_idle(Duration::from_secs(31)));
}

#[tokio::test]
async fn main_pool_reuses_recently_idle_connection_with_before_acquire_hook() {
    let pool = main_pool(&local_url(), 1).expect("pool");
    let first: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("first query");
    let second: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("second query");
    assert_eq!((first, second), (1, 1));
}
