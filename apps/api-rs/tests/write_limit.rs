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
async fn ac_4_a_locked_or_revoked_session_counts_only_by_address() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let (h, an, binh) = harness().await?;
    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(an.to_string())
        .execute(&h.pool)
        .await?;
    sqlx::query(
        r#"UPDATE "User" SET "sessionsValidFrom" = '2026-11-20T04:00:00Z' WHERE id = $1::text::uuid"#,
    )
    .bind(binh.to_string())
    .execute(&h.pool)
    .await?;
    for (who, ip) in [(an, "203.0.113.20"), (binh, "203.0.113.21")] {
        for n in 1..=61 {
            let answer = send(&h, "POST", &cancel_path(), Some(who), ip).await?;
            assert_ne!(answer.status, StatusCode::TOO_MANY_REQUESTS, "write {n}");
        }
    }
    let users: i64 = h
        .count(r#"SELECT count(*) FROM "AuthThrottle" WHERE key LIKE 'write-user:%'"#)
        .await?;
    assert_eq!(users, 0);
    Ok(())
}

#[tokio::test]
async fn ac_5_mcp_calls_keep_their_own_per_user_limit() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let (h, an, _) = harness().await?;
    for n in 1..=61 {
        let answer = send(&h, "POST", "/api/mcp", Some(an), "203.0.113.30").await?;
        assert_ne!(answer.body["message"], SLOW_DOWN, "call {n}");
    }
    Ok(())
}

#[tokio::test]
async fn ac_6_a_delete_counts_and_one_ipv6_64_shares_the_budget() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let (h, _, _) = harness().await?;
    let path = format!("/api/me/access-tokens/{MISSING}");
    for n in 1..=300u32 {
        let ip = format!("2001:db8:1:2::{n:x}");
        let answer = send(&h, "DELETE", &path, None, &ip).await?;
        assert_ne!(answer.status, StatusCode::TOO_MANY_REQUESTS, "write {n}");
    }
    let same = send(&h, "DELETE", &path, None, "2001:db8:1:2:ffff::1").await?;
    assert_eq!(same.status, StatusCode::TOO_MANY_REQUESTS);
    let other = send(&h, "DELETE", &path, None, "2001:db8:1:3::1").await?;
    assert_ne!(other.status, StatusCode::TOO_MANY_REQUESTS);
    Ok(())
}
