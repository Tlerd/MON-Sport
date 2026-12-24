use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router};
use monsport_api::modules::database::{SystemClock, health_pool, main_pool};
use serde_json::{Value, json};
use tower::ServiceExt;

const DEAD_URL: &str = "postgresql://monsport:monsport@127.0.0.1:1/none";

async fn send(method: &str, uri: &str) -> (StatusCode, Value) {
    let state = AppState::new(
        main_pool(DEAD_URL, 1).expect("pool"),
        health_pool(DEAD_URL, 1).expect("pool"),
        Arc::new(SystemClock),
    );
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .expect("request");
    let response = build_router(state)
        .oneshot(request)
        .await
        .expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn cannot(route: &str) -> Value {
    json!({ "message": format!("Cannot {route}"), "error": "Not Found", "statusCode": 404 })
}

#[tokio::test]
async fn ac_1_one_trailing_slash_reaches_the_same_route() {
    let (status, _) = send("GET", "/api/auth/me/").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send("GET", "/api/courts/abc/availability/?date=x").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn ac_1_two_trailing_slashes_are_not_a_route() {
    let (status, body) = send("GET", "/api/venues//").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, cannot("GET /api/venues//"));
}

#[tokio::test]
async fn ac_1_an_unknown_path_answers_the_nest_404() {
    let (status, body) = send("GET", "/api/admin/zzz?a=1").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, cannot("GET /api/admin/zzz?a=1"));
}

#[tokio::test]
async fn ac_1_an_unknown_method_answers_the_nest_404() {
    for method in ["OPTIONS", "DELETE", "PUT"] {
        let (status, body) = send(method, "/api/venues").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, cannot(&format!("{method} /api/venues")));
    }
}

async fn post_register(content_type: &str, body: String) -> (StatusCode, Value) {
    let state = AppState::new(
        main_pool(DEAD_URL, 1).expect("pool"),
        health_pool(DEAD_URL, 1).expect("pool"),
        Arc::new(SystemClock),
    );
    let request = Request::post("/api/auth/register")
        .header("content-type", content_type)
        .body(Body::from(body))
        .expect("request");
    let response = build_router(state)
        .oneshot(request)
        .await
        .expect("response");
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
async fn ac_5_a_body_that_is_not_json_is_invalid_data() {
    let (status, body) = post_register("text/plain", "{}".to_owned()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["message"], json!("Dữ liệu không hợp lệ"));
}

#[tokio::test]
async fn ac_5_a_body_over_the_limit_answers_the_nest_413() {
    let large = format!(r#"{{"a":"{}"}}"#, "x".repeat(110_000));
    let (status, body) = post_register("application/json", large).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        body,
        json!({ "message": "request entity too large", "statusCode": 413 })
    );
}
