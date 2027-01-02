mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::{DB_LOCK, Harness, MISSING, TestResult, at, session_cookie};
use http_body_util::BodyExt;
use monsport_api::modules::database::Clock;
use serde_json::Value;
use time::Duration;
use tower::ServiceExt;
use uuid::Uuid;

const SLOW_DOWN: &str = "Bạn thao tác quá nhanh. Hãy thử lại sau ít phút";

struct Answer {
    status: StatusCode,
    retry_after: Option<String>,
    body: Value,
}

async fn send(
    h: &Harness,
    method: &str,
    path: &str,
    who: Option<Uuid>,
    ip: &str,
) -> TestResult<Answer> {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("x-forwarded-for", ip);
    if let Some(id) = who {
        builder = builder.header(header::COOKIE, session_cookie(id, h.clock.now())?);
    }
    let response = h.app.clone().oneshot(builder.body(Body::empty())?).await?;
    let status = response.status();
    let retry_after = response
        .headers()
        .get(header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let bytes = response.into_body().collect().await?.to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok(Answer {
        status,
        retry_after,
        body,
    })
}

fn cancel_path() -> String {
    format!("/api/bookings/{MISSING}/cancel")
}

async fn harness() -> TestResult<(Harness, Uuid, Uuid)> {
    let h = Harness::new(at("2026-11-20T10:00:00+07:00")?).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let binh = h.user("Bình", "0901234568", "USER", None).await?;
    Ok((h, an, binh))
}

#[tokio::test]
async fn ac_1_a_user_gets_429_after_60_writes_in_a_minute() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let (h, an, binh) = harness().await?;
    for n in 1..=60 {
        let answer = send(&h, "POST", &cancel_path(), Some(an), "203.0.113.1").await?;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "write {n}");
    }
    let blocked = send(&h, "POST", &cancel_path(), Some(an), "203.0.113.2").await?;
    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(blocked.body["message"], SLOW_DOWN);
    assert_eq!(blocked.retry_after.as_deref(), Some("60"));

    let read = send(&h, "GET", "/api/bookings/mine", Some(an), "203.0.113.1").await?;
    assert_ne!(read.status, StatusCode::TOO_MANY_REQUESTS);
    let other = send(&h, "POST", &cancel_path(), Some(binh), "203.0.113.1").await?;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn ac_2_writes_work_again_when_the_minute_is_over() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let (h, an, _) = harness().await?;
    for _ in 0..61 {
        send(&h, "POST", &cancel_path(), Some(an), "203.0.113.1").await?;
    }
    h.clock.set(h.clock.now() + Duration::seconds(30));
    let still = send(&h, "POST", &cancel_path(), Some(an), "203.0.113.1").await?;
    assert_eq!(still.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(still.retry_after.as_deref(), Some("30"));
    h.clock.set(h.clock.now() + Duration::seconds(31));
    let again = send(&h, "POST", &cancel_path(), Some(an), "203.0.113.1").await?;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn ac_3_one_address_gets_429_after_300_writes_in_a_minute() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let (h, _, _) = harness().await?;
    for n in 1..=300 {
        let answer = send(&h, "POST", "/api/auth/logout", None, "198.51.100.7").await?;
        assert_ne!(answer.status, StatusCode::TOO_MANY_REQUESTS, "write {n}");
    }
    let blocked = send(&h, "POST", "/api/auth/logout", None, "198.51.100.7").await?;
    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
    let other = send(&h, "POST", "/api/auth/logout", None, "198.51.100.8").await?;
    assert_ne!(other.status, StatusCode::TOO_MANY_REQUESTS);
    Ok(())
}

#[tokio::test]
async fn ac_4_a_bearer_token_has_its_own_budget() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let (h, _, _) = harness().await?;
    let with_token = |token: &'static str| {
        let app = h.app.clone();
        async move {
            let request = Request::builder()
                .method("POST")
                .uri("/api/mcp")
                .header("x-forwarded-for", "203.0.113.9")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())?;
            TestResult::Ok(app.oneshot(request).await?.status())
        }
    };
    for _ in 0..60 {
        assert_ne!(with_token("mst_one").await?, StatusCode::TOO_MANY_REQUESTS);
    }
    assert_eq!(with_token("mst_one").await?, StatusCode::TOO_MANY_REQUESTS);
    assert_ne!(with_token("mst_two").await?, StatusCode::TOO_MANY_REQUESTS);
    Ok(())
}
