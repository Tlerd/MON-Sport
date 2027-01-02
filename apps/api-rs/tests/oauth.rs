mod common;
mod oauth_world;

use axum::http::StatusCode;
use common::{DB_LOCK, TestResult};
use monsport_api::app::{AppState, build_router};
use monsport_api::modules::oauth::OAuthState;
use oauth_world::{
    CALLBACK, CLIENT, ORIGIN, RESOURCE, Raw, START, StubReply, challenge, cimd, param, raw, sha,
    world,
};
use serde_json::{Value, json};

const DATA_READ: [&str; 4] = [
    "Tên của bạn",
    "Booking của bạn: sân, giờ, giá, trạng thái",
    "Trận bạn mở hoặc đã vào, và phòng chờ ghép trận",
    "AI không thấy số điện thoại, mật khẩu hay email của bạn",
];
const DONE: &str = "Yêu cầu đã được xử lý";
const EXPIRED: &str = "Yêu cầu đã hết hạn. Nối lại từ Claude";
const NOT_FOUND: &str = "Không tìm thấy yêu cầu";
const FULL: &str = "Bạn đã có 10 kết nối AI. Thu hồi một kết nối trước";

fn client_error_page(reply: &Raw) {
    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.text);
    assert_eq!(reply.header("content-type"), "text/html; charset=utf-8");
    assert!(
        reply
            .text
            .contains("Ứng dụng này không nối được với MONSPORT")
    );
    assert_eq!(reply.header("location"), "");
}

async fn requests(w: &oauth_world::World) -> TestResult<i64> {
    w.h.count(r#"SELECT COUNT(*) FROM "OAuthRequest""#).await
}

#[tokio::test]
async fn ac_2_metadata_documents_and_no_openid_configuration() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let resource = w
        .get("/.well-known/oauth-protected-resource/api/mcp")
        .await?;
    assert_eq!(resource.status, StatusCode::OK);
    assert_eq!(resource.header("cache-control"), "public, max-age=3600");
    assert_eq!(
        resource.json(),
        json!({
            "resource": RESOURCE,
            "authorization_servers": [ORIGIN],
            "scopes_supported": ["read", "book", "offline_access"],
            "bearer_methods_supported": ["header"],
        })
    );
    let server = w.get("/.well-known/oauth-authorization-server").await?;
    assert_eq!(server.status, StatusCode::OK);
    assert_eq!(server.header("cache-control"), "public, max-age=3600");
    assert_eq!(
        server.json(),
        json!({
            "issuer": ORIGIN,
            "authorization_endpoint": format!("{ORIGIN}/api/oauth/authorize"),
            "token_endpoint": format!("{ORIGIN}/api/oauth/token"),
            "response_types_supported": ["code"],
            "grant_types_supported": ["authorization_code", "refresh_token"],
            "code_challenge_methods_supported": ["S256"],
            "token_endpoint_auth_methods_supported": ["none"],
            "client_id_metadata_document_supported": true,
            "scopes_supported": ["read", "book", "offline_access"],
            "authorization_response_iss_parameter_supported": true,
        })
    );
    let other = w.get("/.well-known/openid-configuration").await?;
    assert_eq!(other.status, StatusCode::NOT_FOUND);

    let mut off = AppState::new(w.h.pool.clone(), w.h.pool.clone(), w.h.clock.clone());
    off.oauth = OAuthState::new(None, None);
    let app = build_router(off);
    let unset = json!({ "statusCode": 404, "message": "Not Found" });
    for (method, path) in [
        ("GET", "/.well-known/oauth-protected-resource/api/mcp"),
        ("GET", "/.well-known/oauth-authorization-server"),
        ("GET", "/api/oauth/authorize?client_id=x"),
        ("POST", "/api/oauth/token"),
    ] {
        let reply = raw(app.clone(), method, path, &[], None).await?;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(reply.json(), unset, "{path}");
    }
    assert_eq!(
        w.h.count(r#"SELECT COUNT(*) FROM "AuthThrottle" WHERE key LIKE 'oauth-%'"#)
            .await?,
        0
    );
    Ok(())
}

#[tokio::test]
async fn ac_4_authorize_stores_a_request_and_redirects_to_consent() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let stale = w.hand_request(w.an, "2026-11-29T00:00:00Z").await?;
    let reply = w.authorize(&[]).await?;
    assert_eq!(reply.status, StatusCode::FOUND, "{}", reply.text);
    let target = reply.location()?;
    assert!(
        target
            .as_str()
            .starts_with(&format!("{ORIGIN}/ket-noi-ai/cho-phep?yeu-cau="))
    );
    let id = param(&target, "yeu-cau").ok_or("no id")?;
    let row: (String, String, String, String, String, Option<String>, i64) = sqlx::query_as(
        r#"SELECT "clientId", "clientName", "redirectUri", "codeChallenge", scope, state,
                  (EXTRACT(EPOCH FROM "expiresAt" - "createdAt") * 1000)::bigint
           FROM "OAuthRequest" WHERE id = $1::text::uuid AND "userId" IS NULL"#,
    )
    .bind(&id)
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(row.0, CLIENT);
    assert_eq!(row.1, "Claude");
    assert_eq!(row.2, CALLBACK);
    assert_eq!(row.3, challenge());
    assert_eq!(row.4, "read book offline_access");
    assert_eq!(row.5.as_deref(), Some("xyz"));
    assert_eq!(row.6, 600_000);
    assert_eq!(
        w.stub.hits(),
        vec!["/oauth/mcp-oauth-client-metadata identity"]
    );
    let gone: i64 =
        sqlx::query_scalar(r#"SELECT COUNT(*) FROM "OAuthRequest" WHERE "codeHash" = $1"#)
            .bind(sha(&stale))
            .fetch_one(&w.h.pool)
            .await?;
    assert_eq!(gone, 0);
    Ok(())
}

#[tokio::test]
async fn ac_5_client_errors_give_the_400_page_and_no_row() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for client in [
        "https://la.example/x",
        "http://claude.ai/x",
        "https://user@claude.ai/x",
        "https://claude.ai.la.example/x",
        "not a url",
    ] {
        client_error_page(&w.authorize(&[("client_id", Some(client))]).await?);
    }
    client_error_page(&w.authorize(&[("client_id", None)]).await?);
    client_error_page(&w.authorize(&[("redirect_uri", Some(""))]).await?);
    let long = format!("https://claude.ai/{}", "x".repeat(500));
    client_error_page(&w.authorize(&[("client_id", Some(&long))]).await?);
    let base = oauth_world::authorize_path(&[]);
    client_error_page(&w.get(&format!("{base}&client_id=x")).await?);
    client_error_page(&w.get(&format!("{base}&other=1&other=2")).await?);
    assert_eq!(w.stub.hits().len(), 0);

    let mut mismatch = cimd();
    mismatch["client_id"] = json!("https://claude.ai/other");
    let mut secret = cimd();
    secret["token_endpoint_auth_method"] = json!("client_secret_basic");
    let mut control = cimd();
    control["client_name"] = json!("Cl\u{7}aude");
    let mut big = cimd();
    big["padding"] = json!("x".repeat(11_000));
    for reply in [
        StubReply::Json(mismatch),
        StubReply::Json(secret),
        StubReply::Json(control),
        StubReply::Json(big),
        StubReply::Bytes(b"<html>".to_vec()),
        StubReply::Status(500),
        StubReply::Redirect,
    ] {
        w.stub.set(reply);
        client_error_page(&w.authorize(&[]).await?);
    }

    w.stub.set(StubReply::Json(cimd()));
    let elsewhere = "https://claude.ai/elsewhere";
    client_error_page(&w.authorize(&[("redirect_uri", Some(elsewhere))]).await?);
    for bad in [
        "http://la.example/cb",
        "https://claude.ai/cb#frag",
        "http://localhost.la.example/cb",
        "claude://cb",
        "nonsense",
    ] {
        let mut doc = cimd();
        doc["redirect_uris"] = json!([bad]);
        w.stub.set(StubReply::Json(doc));
        client_error_page(&w.authorize(&[("redirect_uri", Some(bad))]).await?);
    }
    assert_eq!(requests(&w).await?, 0);
    Ok(())
}

#[tokio::test]
async fn ac_5_redirect_errors_carry_error_state_and_iss() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let long_state = "s".repeat(501);
    let long_scope = format!("read{}book", " ".repeat(100));
    let cases: &[(&str, Option<&str>, &str)] = &[
        ("response_type", Some("token"), "unsupported_response_type"),
        ("response_type", None, "unsupported_response_type"),
        ("code_challenge_method", Some("plain"), "invalid_request"),
        ("code_challenge_method", None, "invalid_request"),
        ("code_challenge", Some("short"), "invalid_request"),
        ("code_challenge", None, "invalid_request"),
        (
            "resource",
            Some("https://la.example/api/mcp"),
            "invalid_target",
        ),
        ("resource", None, "invalid_target"),
        ("scope", Some("read admin"), "invalid_scope"),
        ("scope", Some("read\u{85}book"), "invalid_scope"),
        ("scope", Some(&long_scope), "invalid_scope"),
        ("state", Some("a\u{0}b"), "invalid_request"),
        ("state", Some(&long_state), "invalid_request"),
    ];
    for (name, value, error) in cases {
        let reply = w.authorize(&[(name, *value)]).await?;
        assert_eq!(reply.status, StatusCode::FOUND, "{name} {value:?}");
        let target = reply.location()?;
        assert!(target.as_str().starts_with(&format!("{CALLBACK}?")));
        assert_eq!(
            param(&target, "error").as_deref(),
            Some(*error),
            "{name} {value:?}"
        );
        assert_eq!(param(&target, "iss").as_deref(), Some(ORIGIN));
        let state = if *name == "state" {
            *value
        } else {
            Some("xyz")
        };
        assert_eq!(param(&target, "state").as_deref(), state);
    }
    assert_eq!(requests(&w).await?, 0);

    let loopback = "http://127.0.0.1:8765/cb?a=b%20c&error=old";
    let mut doc = cimd();
    doc["redirect_uris"] = json!([loopback]);
    w.stub.set(StubReply::Json(doc));
    let reply = w
        .authorize(&[
            ("redirect_uri", Some(loopback)),
            ("response_type", Some("token")),
        ])
        .await?;
    assert_eq!(
        reply.header("location"),
        "http://127.0.0.1:8765/cb?a=b+c&error=unsupported_response_type&state=xyz&iss=https%3A%2F%2Fmonsport.test"
    );
    Ok(())
}

#[tokio::test]
async fn ac_6_consent_view_and_approve_give_a_code_and_store_only_its_hash() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.request_id(&[]).await?;
    let cookie = w.cookie(w.an)?;
    let view = raw(
        w.h.app.clone(),
        "GET",
        &format!("/api/oauth/requests/{id}"),
        &[("cookie", &cookie)],
        None,
    )
    .await?;
    assert_eq!(view.status, StatusCode::OK);
    assert_eq!(
        view.json(),
        json!({
            "clientName": "Claude",
            "clientHost": "claude.ai",
            "scopes": ["read", "book"],
            "dataRead": DATA_READ,
        })
    );
    let reply = w.approve(w.an, &id, &["read", "book"]).await?;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    let target = url::Url::parse(reply.json()["redirectTo"].as_str().ok_or("no url")?)?;
    assert!(target.as_str().starts_with(&format!("{CALLBACK}?code=")));
    let code = param(&target, "code").ok_or("no code")?;
    assert_eq!(code.len(), 43);
    assert_eq!(param(&target, "state").as_deref(), Some("xyz"));
    assert_eq!(param(&target, "iss").as_deref(), Some(ORIGIN));
    let row: (String, String, String, i64) = sqlx::query_as(
        r#"SELECT "userId"::text, "grantedScope", "codeHash",
                  (EXTRACT(EPOCH FROM "codeExpiresAt") * 1000)::bigint
           FROM "OAuthRequest" WHERE id = $1::text::uuid"#,
    )
    .bind(&id)
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(row.0, w.an.to_string());
    assert_eq!(row.1, "read book offline_access");
    assert_eq!(row.2, sha(&code));
    assert_eq!(row.3, common::ms_of(common::at(START)?)? + 60_000);
    Ok(())
}

#[tokio::test]
async fn ac_7_deny_expiry_replay_origin_and_roles() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.request_id(&[]).await?;
    let none: Value = json!({});
    assert_eq!(
        w.decide(None, &id, "approve", none.clone(), None)
            .await?
            .status,
        StatusCode::UNAUTHORIZED
    );
    for who in [w.binh, w.admin] {
        let reply = w
            .decide(Some(who), &id, "approve", none.clone(), None)
            .await?;
        assert_eq!(reply.status, StatusCode::FORBIDDEN);
    }
    let body = json!({ "scopes": ["read"] });
    for origin in ["https://la.example", "null"] {
        for action in ["approve", "deny"] {
            let reply = w
                .decide(Some(w.an), &id, action, body.clone(), Some(origin))
                .await?;
            assert_eq!(reply.status, StatusCode::FORBIDDEN, "{origin} {action}");
        }
    }
    let cookie = w.cookie(w.an)?;
    let twice = raw(
        w.h.app.clone(),
        "POST",
        &format!("/api/oauth/requests/{id}/deny"),
        &[
            ("cookie", &cookie),
            ("origin", ORIGIN),
            ("origin", "https://la.example"),
        ],
        None,
    )
    .await?;
    assert_eq!(twice.status, StatusCode::FORBIDDEN);
    for bad in [
        json!({}),
        json!({ "scopes": [] }),
        json!({ "scopes": "read" }),
        json!({ "scopes": ["offline_access"] }),
        json!({ "scopes": ["read"], "userId": "x" }),
        json!(["read"]),
    ] {
        let reply = w
            .decide(Some(w.an), &id, "approve", bad.clone(), None)
            .await?;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{bad}");
        assert_eq!(reply.json()["message"], "Dữ liệu không hợp lệ");
    }
    for unknown in [common::MISSING, "not-a-uuid"] {
        let reply = w.approve(w.an, unknown, &["read"]).await?;
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
        assert_eq!(reply.json()["message"], NOT_FOUND);
    }

    let denied = w
        .decide(Some(w.an), &id, "deny", json!({}), Some(ORIGIN))
        .await?;
    assert_eq!(denied.status, StatusCode::OK, "{}", denied.text);
    let target = url::Url::parse(denied.json()["redirectTo"].as_str().ok_or("no url")?)?;
    assert_eq!(param(&target, "error").as_deref(), Some("access_denied"));
    assert_eq!(param(&target, "state").as_deref(), Some("xyz"));
    assert_eq!(param(&target, "iss").as_deref(), Some(ORIGIN));
    let marked = w
        .h
        .count(r#"SELECT COUNT(*) FROM "OAuthRequest" WHERE "deniedAt" IS NOT NULL AND "codeHash" IS NULL"#)
        .await?;
    assert_eq!(marked, 1);
    let again = w.approve(w.an, &id, &["read"]).await?;
    assert_eq!(again.status, StatusCode::CONFLICT);
    assert_eq!(again.json()["message"], DONE);

    let approved = w.request_id(&[]).await?;
    assert_eq!(
        w.approve(w.an, &approved, &["read"]).await?.status,
        StatusCode::OK
    );
    let late_deny = w
        .decide(Some(w.bao), &approved, "deny", json!({}), None)
        .await?;
    assert_eq!(late_deny.status, StatusCode::CONFLICT);
    assert_eq!(
        w.approve(w.bao, &approved, &["read"]).await?.status,
        StatusCode::CONFLICT
    );

    let stale = w.request_id(&[]).await?;
    w.h.clock.set(common::at("2026-12-01T03:10:00Z")?);
    let expired = w.approve(w.an, &stale, &["read"]).await?;
    assert_eq!(expired.status, StatusCode::GONE);
    assert_eq!(expired.json()["message"], EXPIRED);
    Ok(())
}

#[tokio::test]
async fn ac_14_ten_connections_refuse_an_approve_and_parallel_approves_give_one() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for _ in 0..9 {
        w.seed_connection(w.an, START).await?;
    }
    w.seed_connection(w.an, "2026-09-01T00:00:00Z").await?;
    let first = w.request_id(&[]).await?;
    let second = w.request_id(&[]).await?;
    let (a, b) = tokio::join!(
        w.approve(w.an, &first, &["read"]),
        w.approve(w.an, &second, &["read"])
    );
    let (a, b) = (a?, b?);
    let mut statuses = [a.status.as_u16(), b.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409]);
    let full = if a.status == StatusCode::CONFLICT {
        a
    } else {
        b
    };
    assert_eq!(full.json()["message"], FULL);
    Ok(())
}

#[tokio::test]
async fn ac_15_the_61st_authorize_in_a_minute_gives_429_with_no_fetch() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let bad = [("response_type", Some("token"))];
    for _ in 0..60 {
        assert_eq!(w.authorize(&bad).await?.status, StatusCode::FOUND);
    }
    let reply = w.authorize(&bad).await?;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        reply.json(),
        json!({ "message": "Quá nhiều lệnh. Thử lại sau" })
    );
    assert_eq!(w.stub.hits().len(), 60);
    let key: String = sqlx::query_scalar(r#"SELECT key FROM "AuthThrottle""#)
        .fetch_one(&w.h.pool)
        .await?;
    assert!(key.starts_with("oauth-authorize-ip:") && !key.contains("unknown"));
    Ok(())
}
