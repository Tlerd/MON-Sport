mod common;

use std::net::SocketAddr;
use std::process::Command;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, State};
use axum::http::{Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use common::{DB_LOCK, FixedClock, PASSWORD, TestResult, db_url, ms_of, session_cookie};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router};
use monsport_api::modules::auth::Passwords;
use monsport_api::modules::auth::google::{GoogleConfig, GoogleState, Provider, TestSetup};
use monsport_api::modules::database::{SystemClock, health_pool, main_pool};
use monsport_api::modules::export::{export_user, parse_export_args};
use monsport_api::modules::otp::{OtpConfig, OtpProvider, OtpState};
use monsport_api::modules::retention::purge_expired;
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use time::OffsetDateTime;
use tower::ServiceExt;
use uuid::Uuid;

#[derive(Clone, Default)]
struct TokenStub {
    reply: Arc<Mutex<Option<(StatusCode, Value)>>>,
}

async fn token_endpoint(State(stub): State<TokenStub>) -> impl IntoResponse {
    let reply = stub.reply.lock().ok().and_then(|r| r.clone());
    let (status, body) = reply.unwrap_or((StatusCode::BAD_REQUEST, json!({})));
    (status, axum::Json(body))
}

async fn clean_tables(pool: &PgPool) -> TestResult {
    sqlx::query(
        r#"TRUNCATE "AuthEvent", "DataRequest", "PlayerRating", "AccessToken", "OAuthRequest", "OAuthConnection", "Notification", "MatchPlayer", "Match", "Booking", "Court", "Venue", "PhoneOtp", "DevOtpOutbox", "AuthThrottle", "User" CASCADE"#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn send_req(
    app: &Router,
    req: Request<Body>,
) -> TestResult<(StatusCode, Vec<String>, Value)> {
    let response = app.clone().oneshot(req).await?;
    let status = response.status();
    let cookies = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok().map(str::to_owned))
        .collect();
    let bytes = response.into_body().collect().await?.to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Ok((status, cookies, body))
}

fn cookie_pair(cookies: &[String], name: &str) -> TestResult<String> {
    let prefix = format!("{name}=");
    let found = cookies.iter().find_map(|c| {
        let pair = c.split(';').next().unwrap_or_default();
        (pair.starts_with(&prefix) && pair.len() > prefix.len()).then(|| pair.to_owned())
    });
    Ok(found.ok_or(format!("missing cookie {name}"))?)
}

fn make_id_token(sub: &str, nonce: &str) -> String {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let h = URL_SAFE_NO_PAD.encode(json!({ "alg": "RS256" }).to_string());
    let c = URL_SAFE_NO_PAD.encode(
        json!({
            "iss": "https://accounts.google.com",
            "aud": "test-client",
            "sub": sub,
            "nonce": nonce,
            "iat": now,
            "exp": now + 3600,
            "email": "player@example.com",
            "email_verified": true,
            "name": "Player Google"
        })
        .to_string(),
    );
    format!("{h}.{c}.c2ln")
}

#[tokio::test]
async fn ac_1_password_login_and_logout_write_auth_events_without_secrets() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let url = db_url();
    let pool = main_pool(&url, 4)?;
    clean_tables(&pool).await?;

    let now = OffsetDateTime::now_utc();
    let clock = Arc::new(FixedClock::new(now));
    let app = build_router(AppState::new(
        pool.clone(),
        health_pool(&url, 1)?,
        clock.clone(),
    ));

    let user_id = Uuid::now_v7();
    let pw_hash = Passwords::new()
        .hash(PASSWORD)
        .await
        .map_err(|_| "hash failed")?;
    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, "consentAt", "consentVersion")
           VALUES ($1::text::uuid, 'An', '0901234567', $2, 'USER'::"Role", now(), '2026-12-03')"#,
    )
    .bind(user_id.to_string())
    .bind(&pw_hash)
    .execute(&pool)
    .await?;

    let mut wrong_req = Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", "198.51.100.1, 203.0.113.7")
        .body(Body::from(
            json!({ "phone": "0901234567", "password": "wrong-password" }).to_string(),
        ))?;
    wrong_req
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([10, 0, 0, 1], 4000))));
    let (st, _, _) = send_req(&app, wrong_req).await?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let count: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "AuthEvent""#)
        .fetch_one(&pool)
        .await?;
    assert_eq!(count, 0);

    let mut login_req = Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", "198.51.100.1, 203.0.113.7")
        .body(Body::from(
            json!({ "phone": "0901234567", "password": PASSWORD }).to_string(),
        ))?;
    login_req
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([10, 0, 0, 1], 4000))));
    let (st, cookies, _) = send_req(&app, login_req).await?;
    assert_eq!(st, StatusCode::OK);
    let session = cookie_pair(&cookies, "session")?;

    let mut port_req = Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", "203.0.113.8")
        .header("x-client-port", "54321")
        .body(Body::from(
            json!({ "phone": "0901234567", "password": PASSWORD }).to_string(),
        ))?;
    port_req
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([10, 0, 0, 2], 4444))));
    let (st, _, _) = send_req(&app, port_req).await?;
    assert_eq!(st, StatusCode::OK);

    let anon_logout = Request::post("/api/auth/logout").body(Body::empty())?;
    let (st, _, _) = send_req(&app, anon_logout).await?;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let logout_req = Request::post("/api/auth/logout")
        .header(header::COOKIE, session)
        .header("x-forwarded-for", "203.0.113.9")
        .body(Body::empty())?;
    let (st, _, _) = send_req(&app, logout_req).await?;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let rows = sqlx::query(
        r#"SELECT id::text AS id, "userId"::text AS user_id, kind::text AS kind, ip, "sourcePort"
           FROM "AuthEvent" ORDER BY id ASC"#,
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(rows.len(), 3);

    for row in &rows {
        let id_str: String = row.try_get("id")?;
        let parsed = Uuid::parse_str(&id_str)?;
        assert_eq!(parsed.get_version_num(), 7);
        let uid: String = row.try_get("user_id")?;
        assert_eq!(uid, user_id.to_string());
    }

    assert_eq!(rows[0].try_get::<String, _>("kind")?, "LOGIN");
    assert_eq!(rows[0].try_get::<String, _>("ip")?, "203.0.113.7");
    assert_eq!(rows[0].try_get::<Option<i32>, _>("sourcePort")?, None);

    assert_eq!(rows[1].try_get::<String, _>("kind")?, "LOGIN");
    assert_eq!(rows[1].try_get::<String, _>("ip")?, "203.0.113.8");
    assert_eq!(rows[1].try_get::<Option<i32>, _>("sourcePort")?, None);

    assert_eq!(rows[2].try_get::<String, _>("kind")?, "LOGOUT");
    assert_eq!(rows[2].try_get::<String, _>("ip")?, "203.0.113.9");
    assert_eq!(rows[2].try_get::<Option<i32>, _>("sourcePort")?, None);

    Ok(())
}

#[tokio::test]
async fn ac_2_google_and_otp_login_write_auth_events() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let url = db_url();
    let pool = main_pool(&url, 4)?;
    clean_tables(&pool).await?;

    let stub = TokenStub::default();
    let routes = Router::new()
        .route("/token", post(token_endpoint))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move { axum::serve(listener, routes).await });

    let google = GoogleState::new(GoogleConfig::default());
    google.set_test_setup(Some(TestSetup {
        config: GoogleConfig {
            enabled: true,
            client_id: "test-client".to_owned(),
            client_secret: "test-secret".to_owned(),
            redirect_uri: "http://localhost:3000/api/auth/google/callback".to_owned(),
        },
        provider: Some(Provider {
            issuer: "https://accounts.google.com".to_owned(),
            authorization_endpoint: "https://accounts.google.com/o/oauth2/v2/auth".to_owned(),
            token_endpoint: format!("http://{addr}/token"),
            id_token_signing_alg_values_supported: json!(["RS256"]),
            authorization_response_iss_parameter_supported: Value::Null,
        }),
        discovery_url: None,
    }));

    let clock = Arc::new(FixedClock::new(OffsetDateTime::now_utc()));
    let mut state = AppState::new(pool.clone(), health_pool(&url, 1)?, clock);
    state.google = google;
    state.otp = OtpState::new(OtpConfig {
        provider: OtpProvider::Dev,
        daily_cap: 200.0,
    });
    let app = build_router(state);

    let verified_id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "googleSub", "phoneVerifiedAt")
           VALUES ($1::text::uuid, 'Verified', '0901111111', 'sub-verified', now())"#,
    )
    .bind(verified_id.to_string())
    .execute(&pool)
    .await?;

    let unverified_id = Uuid::now_v7();
    let pw_hash = Passwords::new()
        .hash(PASSWORD)
        .await
        .map_err(|_| "hash failed")?;
    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash", "googleSub", "phoneVerifiedAt")
           VALUES ($1::text::uuid, 'Unverified', '0902222222', $2, 'sub-unverified', NULL)"#,
    )
    .bind(unverified_id.to_string())
    .bind(&pw_hash)
    .execute(&pool)
    .await?;

    let start_and_cb = |sub: &'static str, ip: &'static str| {
        let app = app.clone();
        let stub = stub.clone();
        async move {
            let (st, cookies, _) = send_req(
                &app,
                Request::get("/api/auth/google/start").body(Body::empty())?,
            )
            .await?;
            assert_eq!(st, StatusCode::FOUND);
            let flow_cookie = cookie_pair(&cookies, "google_flow")?;
            let response = app
                .clone()
                .oneshot(Request::get("/api/auth/google/start").body(Body::empty())?)
                .await?;
            let loc = response
                .headers()
                .get(header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or("missing location")?
                .to_owned();
            let flow_cookie_2 = response
                .headers()
                .get_all(header::SET_COOKIE)
                .iter()
                .filter_map(|v| v.to_str().ok().map(str::to_owned))
                .collect::<Vec<_>>();
            let flow_cookie = cookie_pair(&flow_cookie_2, "google_flow").unwrap_or(flow_cookie);
            let parsed = url::Url::parse(&loc)?;
            let state_val = parsed
                .query_pairs()
                .find(|(k, _)| k == "state")
                .map(|(_, v)| v.into_owned())
                .ok_or("missing state")?;
            let nonce_val = parsed
                .query_pairs()
                .find(|(k, _)| k == "nonce")
                .map(|(_, v)| v.into_owned())
                .ok_or("missing nonce")?;

            let idt = make_id_token(sub, &nonce_val);
            *stub.reply.lock().map_err(|_| "lock")? = Some((
                StatusCode::OK,
                json!({ "access_token": "a", "token_type": "Bearer", "expires_in": 3599, "id_token": idt }),
            ));
            let cb_req = Request::get(format!(
                "/api/auth/google/callback?state={state_val}&code=auth-code"
            ))
            .header(header::COOKIE, flow_cookie)
            .header("x-forwarded-for", ip)
            .body(Body::empty())?;
            send_req(&app, cb_req).await
        }
    };

    let (st, cookies, _) = start_and_cb("sub-verified", "203.0.113.10").await?;
    assert_eq!(st, StatusCode::FOUND);
    assert!(cookie_pair(&cookies, "session").is_ok());

    let (st, cookies, _) = start_and_cb("sub-unverified", "203.0.113.11").await?;
    assert_eq!(st, StatusCode::FOUND);
    let verify_cookie = cookie_pair(&cookies, "google_verify")?;

    let (st, _, _) = send_req(
        &app,
        Request::post("/api/auth/google/otp")
            .header(header::COOKIE, &verify_cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", "203.0.113.11")
            .body(Body::from(
                json!({ "purpose": "google_verify" }).to_string(),
            ))?,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let code: String = sqlx::query_scalar(
        r#"SELECT code::text FROM "DevOtpOutbox" WHERE phone = '0902222222' ORDER BY id DESC LIMIT 1"#,
    )
    .fetch_one(&pool)
    .await?;

    let (st, cookies, _) = send_req(
        &app,
        Request::post("/api/auth/google/verify")
            .header(header::COOKIE, &verify_cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", "203.0.113.12")
            .header("x-source-port", "60001")
            .body(Body::from(json!({ "code": code }).to_string()))?,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(cookie_pair(&cookies, "session").is_ok());

    let (st, cookies, _) = start_and_cb("sub-new", "203.0.113.13").await?;
    assert_eq!(st, StatusCode::FOUND);
    let pending_cookie = cookie_pair(&cookies, "google_pending")?;

    let (st, _, _) = send_req(
        &app,
        Request::post("/api/auth/google/otp")
            .header(header::COOKIE, &pending_cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", "203.0.113.13")
            .body(Body::from(
                json!({ "purpose": "google_signup", "phone": "0903333333", "consent": true })
                    .to_string(),
            ))?,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let signup_code: String = sqlx::query_scalar(
        r#"SELECT code::text FROM "DevOtpOutbox" WHERE phone = '0903333333' ORDER BY id DESC LIMIT 1"#,
    )
    .fetch_one(&pool)
    .await?;

    let (st, cookies, body) = send_req(
        &app,
        Request::post("/api/auth/google/complete")
            .header(header::COOKIE, &pending_cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", "203.0.113.14")
            .body(Body::from(
                json!({ "name": "New", "phone": "0903333333", "code": signup_code, "consent": true })
                    .to_string(),
            ))?,
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert!(cookie_pair(&cookies, "session").is_ok());
    let new_user_id = body["id"].as_str().ok_or("missing user id")?;

    let rows = sqlx::query(
        r#"SELECT "userId"::text AS user_id, kind::text AS kind, ip, "sourcePort"
           FROM "AuthEvent" ORDER BY id ASC"#,
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[0].try_get::<String, _>("user_id")?,
        verified_id.to_string()
    );
    assert_eq!(rows[0].try_get::<String, _>("ip")?, "203.0.113.10");
    assert_eq!(
        rows[1].try_get::<String, _>("user_id")?,
        unverified_id.to_string()
    );
    assert_eq!(rows[1].try_get::<String, _>("ip")?, "203.0.113.12");
    assert_eq!(rows[1].try_get::<Option<i32>, _>("sourcePort")?, None);
    assert_eq!(rows[2].try_get::<String, _>("user_id")?, new_user_id);
    assert_eq!(rows[2].try_get::<String, _>("ip")?, "203.0.113.14");

    Ok(())
}

#[tokio::test]
async fn ac_3_auth_event_trigger_rejects_update_and_young_delete() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let pool = main_pool(&db_url(), 2)?;
    clean_tables(&pool).await?;

    let user_id = Uuid::now_v7();
    let young_id = Uuid::now_v7();
    let old_id = Uuid::now_v7();

    sqlx::query(
        r#"INSERT INTO "AuthEvent" (id, "userId", kind, at, ip, "sourcePort")
           VALUES ($1::text::uuid, $2::text::uuid, 'LOGIN', now(), '198.51.100.1', NULL),
                  ($3::text::uuid, $2::text::uuid, 'LOGOUT', now() - interval '13 months', '198.51.100.2', 12345)"#,
    )
    .bind(young_id.to_string())
    .bind(user_id.to_string())
    .bind(old_id.to_string())
    .execute(&pool)
    .await?;

    let upd_young =
        sqlx::query(r#"UPDATE "AuthEvent" SET ip = '1.2.3.4' WHERE id = $1::text::uuid"#)
            .bind(young_id.to_string())
            .execute(&pool)
            .await;
    assert!(upd_young.is_err());

    let upd_old = sqlx::query(r#"UPDATE "AuthEvent" SET ip = '1.2.3.4' WHERE id = $1::text::uuid"#)
        .bind(old_id.to_string())
        .execute(&pool)
        .await;
    assert!(upd_old.is_err());

    let del_young = sqlx::query(r#"DELETE FROM "AuthEvent" WHERE id = $1::text::uuid"#)
        .bind(young_id.to_string())
        .execute(&pool)
        .await;
    assert!(del_young.is_err());

    let del_old = sqlx::query(r#"DELETE FROM "AuthEvent" WHERE id = $1::text::uuid"#)
        .bind(old_id.to_string())
        .execute(&pool)
        .await?;
    assert_eq!(del_old.rows_affected(), 1);

    let remaining: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "AuthEvent""#)
        .fetch_one(&pool)
        .await?;
    assert_eq!(remaining, 1);

    Ok(())
}

#[tokio::test]
async fn ac_4_retention_purge_deletes_only_expired_and_old_auth_events() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let pool = main_pool(&url_or_default(), 2)?;
    clean_tables(&pool).await?;

    let user_id = Uuid::now_v7();
    let venue_id = Uuid::now_v7();
    let court_id = Uuid::now_v7();
    let booking_id = Uuid::now_v7();
    let match_id = Uuid::now_v7();
    let notif_id = Uuid::now_v7();
    let data_req_id = Uuid::now_v7();

    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash")
           VALUES ($1::text::uuid, 'User', '0904444444', 'hash')"#,
    )
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'V', 'Addr', '0904444444', 360, 1380)"#,
    )
    .bind(venue_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak")
           VALUES ($1::text::uuid, $2::text::uuid, 'C1', 'BADMINTON', 100000, 120000)"#,
    )
    .bind(court_id.to_string())
    .bind(venue_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
           VALUES ($1::text::uuid, $2::text::uuid, now() + interval '1 day', now() + interval '1 day 1 hour', 'PENDING', 'APP', $3::text::uuid, 100000)"#,
    )
    .bind(booking_id.to_string())
    .bind(court_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, 'BADMINTON', 4, 50000, 'OPEN', 1)"#,
    )
    .bind(match_id.to_string())
    .bind(booking_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Notification" (id, "userId", type, "bookingId", "matchId")
           VALUES ($1::text::uuid, $2::text::uuid, 'BOOKING_REQUESTED', $3::text::uuid, $4::text::uuid)"#,
    )
    .bind(notif_id.to_string())
    .bind(user_id.to_string())
    .bind(booking_id.to_string())
    .bind(match_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "DataRequest" (id, "userId", requester, basis)
           VALUES ($1::text::uuid, $2::text::uuid, 'DPO', 'legal audit')"#,
    )
    .bind(data_req_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "PhoneOtp" ("phoneKey", purpose, "codeHash", attempts, "sentAt", "expiresAt")
           VALUES ('expired-k', 'google_signup', repeat('a', 64), 0, now() - interval '10 minutes', now() - interval '5 minutes'),
                  ('live-k', 'google_signup', repeat('b', 64), 0, now(), now() + interval '5 minutes')"#,
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "DevOtpOutbox" (id, phone, code, "createdAt")
           VALUES ($1::text::uuid, '0904444444', '123456', now() - interval '25 hours'),
                  ($2::text::uuid, '0904444445', '123456', now())"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(Uuid::now_v7().to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "AuthThrottle" (key, count, "windowStart")
           VALUES ('expired-throttle', 3, now() - interval '25 hours'),
                  ('live-throttle', 1, now() - interval '1 hour')"#,
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "OAuthRequest" (id, "clientId", "clientName", "redirectUri", "codeChallenge", scope, resource, "expiresAt", "codeExpiresAt")
           VALUES ($1::text::uuid, 'https://c.example', 'C', 'https://c.example/cb', repeat('a', 43), 'read', 'https://m.example/api/mcp', now() - interval '1 hour', NULL),
                  ($2::text::uuid, 'https://c.example', 'C', 'https://c.example/cb', repeat('a', 43), 'read', 'https://m.example/api/mcp', now() + interval '10 minutes', NULL),
                  ($3::text::uuid, 'https://c.example', 'C', 'https://c.example/cb', repeat('a', 43), 'read', 'https://m.example/api/mcp', now() - interval '1 minute', now() + interval '30 seconds')"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(Uuid::now_v7().to_string())
    .bind(Uuid::now_v7().to_string())
    .execute(&pool)
    .await?;

    let old_event = Uuid::now_v7();
    let keep_13m = Uuid::now_v7();
    let keep_fresh = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "AuthEvent" (id, "userId", kind, at, ip, "sourcePort")
           VALUES ($1::text::uuid, $4::text::uuid, 'LOGIN', now() - interval '25 months', '198.51.100.1', NULL),
                  ($2::text::uuid, $4::text::uuid, 'LOGIN', now() - interval '13 months', '198.51.100.2', NULL),
                  ($3::text::uuid, $4::text::uuid, 'LOGOUT', now(), '198.51.100.3', NULL)"#,
    )
    .bind(old_event.to_string())
    .bind(keep_13m.to_string())
    .bind(keep_fresh.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    let summary = purge_expired(&pool, &SystemClock)
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert_eq!(summary.phone_otp, 1);
    assert_eq!(summary.dev_otp_outbox, 1);
    assert_eq!(summary.auth_throttle, 1);
    assert_eq!(summary.oauth_request, 1);
    assert_eq!(summary.auth_event, 1);

    let phone_otp_left: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "PhoneOtp""#)
        .fetch_one(&pool)
        .await?;
    let outbox_left: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "DevOtpOutbox""#)
        .fetch_one(&pool)
        .await?;
    let throttle_left: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "AuthThrottle""#)
        .fetch_one(&pool)
        .await?;
    let oauth_left: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "OAuthRequest""#)
        .fetch_one(&pool)
        .await?;
    let auth_event_left: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "AuthEvent""#)
        .fetch_one(&pool)
        .await?;

    assert_eq!(phone_otp_left, 1);
    assert_eq!(outbox_left, 1);
    assert_eq!(throttle_left, 1);
    assert_eq!(oauth_left, 2);
    assert_eq!(auth_event_left, 2);

    let untouched: (i64, i64, i64, i64, i64) = (
        sqlx::query_scalar(r#"SELECT count(*) FROM "User""#)
            .fetch_one(&pool)
            .await?,
        sqlx::query_scalar(r#"SELECT count(*) FROM "Booking""#)
            .fetch_one(&pool)
            .await?,
        sqlx::query_scalar(r#"SELECT count(*) FROM "Match""#)
            .fetch_one(&pool)
            .await?,
        sqlx::query_scalar(r#"SELECT count(*) FROM "Notification""#)
            .fetch_one(&pool)
            .await?,
        sqlx::query_scalar(r#"SELECT count(*) FROM "DataRequest""#)
            .fetch_one(&pool)
            .await?,
    );
    assert_eq!(untouched, (1, 1, 1, 1, 1));

    Ok(())
}

fn url_or_default() -> String {
    db_url()
}

#[tokio::test]
async fn ac_5_export_user_prints_json_records_data_request_and_refuses_empty() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let url = db_url();
    let pool = main_pool(&url, 2)?;
    clean_tables(&pool).await?;

    assert!(
        parse_export_args(
            [
                "--id",
                &Uuid::now_v7().to_string(),
                "--requester",
                "",
                "--basis",
                "audit"
            ]
            .into_iter()
            .map(str::to_owned)
        )
        .is_err()
    );
    assert!(
        parse_export_args(
            [
                "--id",
                &Uuid::now_v7().to_string(),
                "--requester",
                "op",
                "--basis",
                "   "
            ]
            .into_iter()
            .map(str::to_owned)
        )
        .is_err()
    );

    let user_id = Uuid::now_v7();
    let venue_id = Uuid::now_v7();
    let court_id = Uuid::now_v7();
    let booking_id = Uuid::now_v7();
    let match_id = Uuid::now_v7();
    let notif_id = Uuid::now_v7();
    let event_id = Uuid::now_v7();

    let secret_pw_hash = "$argon2id$v=19$m=19456,t=2,p=1$secretpasswordhashvalue";
    let secret_access_hash = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let secret_oauth_access_hash =
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let secret_oauth_refresh_hash =
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, email, "consentAt", "consentVersion")
           VALUES ($1::text::uuid, 'Export User', '0905555555', $2, 'USER'::"Role", 'u@example.com', now(), '2026-12-03')"#,
    )
    .bind(user_id.to_string())
    .bind(secret_pw_hash)
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "AccessToken" (id, "userId", name, scope, prefix, "tokenHash", "expiresAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'tok', 'READ'::"AccessTokenScope", 'mst_aaaaaaaa', $3, now() + interval '30 days')"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(user_id.to_string())
    .bind(secret_access_hash)
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "OAuthConnection" (id, "userId", "clientId", "clientName", scope, "accessTokenHash", "accessExpiresAt", "refreshTokenHash")
           VALUES ($1::text::uuid, $2::text::uuid, 'https://c.example', 'C', 'READ'::"AccessTokenScope", $3, now() + interval '1 hour', $4)"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(user_id.to_string())
    .bind(secret_oauth_access_hash)
    .bind(secret_oauth_refresh_hash)
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'V', 'Addr', '0905555555', 360, 1380)"#,
    )
    .bind(venue_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak")
           VALUES ($1::text::uuid, $2::text::uuid, 'C1', 'BADMINTON', 100000, 120000)"#,
    )
    .bind(court_id.to_string())
    .bind(venue_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
           VALUES ($1::text::uuid, $2::text::uuid, now() + interval '1 day', now() + interval '1 day 1 hour', 'CONFIRMED', 'APP', $3::text::uuid, 100000)"#,
    )
    .bind(booking_id.to_string())
    .bind(court_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, 'BADMINTON', 4, 50000, 'OPEN', 1)"#,
    )
    .bind(match_id.to_string())
    .bind(booking_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "MatchPlayer" ("matchId", "userId", status, "joinedAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'ACTIVE'::"MatchPlayerStatus", now())"#,
    )
    .bind(match_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "PlayerRating" ("matchId", "raterId", "playerId", stars, "noShow", "updatedAt")
           VALUES ($1::text::uuid, $2::text::uuid, $2::text::uuid, 5, false, now())"#,
    )
    .bind(match_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Notification" (id, "userId", type, "bookingId", "matchId")
           VALUES ($1::text::uuid, $2::text::uuid, 'BOOKING_CONFIRMED', $3::text::uuid, $4::text::uuid)"#,
    )
    .bind(notif_id.to_string())
    .bind(user_id.to_string())
    .bind(booking_id.to_string())
    .bind(match_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "AuthEvent" (id, "userId", kind, at, ip, "sourcePort")
           VALUES ($1::text::uuid, $2::text::uuid, 'LOGIN', now(), '203.0.113.55', 45678)"#,
    )
    .bind(event_id.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    assert!(
        export_user(&pool, &SystemClock, user_id, "", "Law 91/2025")
            .await
            .is_err()
    );
    assert!(
        export_user(&pool, &SystemClock, user_id, "operator", "   ")
            .await
            .is_err()
    );
    let req_count: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "DataRequest""#)
        .fetch_one(&pool)
        .await?;
    assert_eq!(req_count, 0);

    let bin = env!("CARGO_BIN_EXE_monsport-api");
    let bad_cli = Command::new(bin)
        .env("DATABASE_URL", &url)
        .args([
            "export-user",
            "--id",
            &user_id.to_string(),
            "--requester",
            "",
            "--basis",
            "Law 91/2025",
        ])
        .output()?;
    assert!(!bad_cli.status.success());

    let output = Command::new(bin)
        .env("DATABASE_URL", &url)
        .args([
            "export-user",
            "--id",
            &user_id.to_string(),
            "--requester",
            "DPO Minh",
            "--basis",
            "User DSAR #42",
        ])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let raw_json = String::from_utf8(output.stdout)?;
    assert!(!raw_json.contains(secret_pw_hash));
    assert!(!raw_json.contains("passwordHash"));
    assert!(!raw_json.contains(secret_access_hash));
    assert!(!raw_json.contains(secret_oauth_access_hash));
    assert!(!raw_json.contains(secret_oauth_refresh_hash));

    let doc: Value = serde_json::from_str(&raw_json)?;
    assert_eq!(doc["requester"], "DPO Minh");
    assert_eq!(doc["basis"], "User DSAR #42");
    assert_eq!(doc["profile"]["id"], user_id.to_string());
    assert_eq!(doc["profile"]["phone"], "0905555555");
    assert_eq!(doc["bookings"].as_array().map(Vec::len), Some(1));
    assert_eq!(doc["matches"].as_array().map(Vec::len), Some(1));
    assert_eq!(doc["ratings"].as_array().map(Vec::len), Some(1));
    assert_eq!(doc["notifications"].as_array().map(Vec::len), Some(1));
    assert_eq!(doc["authEvents"].as_array().map(Vec::len), Some(1));
    assert_eq!(doc["authEvents"][0]["sourcePort"], 45678);

    let req_row = sqlx::query(
        r#"SELECT id::text AS id, "userId"::text AS user_id, requester, basis FROM "DataRequest""#,
    )
    .fetch_one(&pool)
    .await?;
    let req_id: String = req_row.try_get("id")?;
    assert_eq!(
        req_row.try_get::<String, _>("user_id")?,
        user_id.to_string()
    );
    assert_eq!(req_row.try_get::<String, _>("requester")?, "DPO Minh");
    assert_eq!(req_row.try_get::<String, _>("basis")?, "User DSAR #42");

    let upd_req =
        sqlx::query(r#"UPDATE "DataRequest" SET requester = 'x' WHERE id = $1::text::uuid"#)
            .bind(&req_id)
            .execute(&pool)
            .await;
    assert!(upd_req.is_err());

    let del_req = sqlx::query(r#"DELETE FROM "DataRequest" WHERE id = $1::text::uuid"#)
        .bind(&req_id)
        .execute(&pool)
        .await;
    assert!(del_req.is_err());

    Ok(())
}

#[tokio::test]
async fn ac_logout_records_once_per_valid_session_only() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let url = db_url();
    let pool = main_pool(&url, 4)?;
    clean_tables(&pool).await?;

    let start = OffsetDateTime::now_utc();
    let clock = Arc::new(FixedClock::new(start));
    let app = build_router(AppState::new(
        pool.clone(),
        health_pool(&url, 1)?,
        clock.clone(),
    ));

    let user_id = Uuid::now_v7();
    let pw_hash = Passwords::new()
        .hash(PASSWORD)
        .await
        .map_err(|_| "hash failed")?;
    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, "consentAt", "consentVersion")
           VALUES ($1::text::uuid, 'An', '0901234567', $2, 'USER'::"Role", now(), '2026-12-03')"#,
    )
    .bind(user_id.to_string())
    .bind(&pw_hash)
    .execute(&pool)
    .await?;

    let session_1 = session_cookie(user_id, start)?;
    let logout_count = || async {
        sqlx::query_scalar::<_, i64>(
            r#"SELECT count(*) FROM "AuthEvent" WHERE "userId" = $1::text::uuid AND kind = 'LOGOUT'"#,
        )
        .bind(user_id.to_string())
        .fetch_one(&pool)
        .await
    };

    for _ in 0..2 {
        let (st, cookies, _) = send_req(
            &app,
            Request::post("/api/auth/logout")
                .header(header::COOKIE, &session_1)
                .body(Body::empty())?,
        )
        .await?;
        assert_eq!(st, StatusCode::NO_CONTENT);
        assert!(
            cookies
                .iter()
                .any(|c| c.starts_with("session=;") && c.contains("Thu, 01 Jan 1970"))
        );
    }
    assert_eq!(logout_count().await?, 1);

    let t2 = start + time::Duration::seconds(2);
    clock.set(t2);
    let session_2 = session_cookie(user_id, t2)?;
    let (st, _, _) = send_req(
        &app,
        Request::post("/api/auth/logout")
            .header(header::COOKIE, &session_2)
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert_eq!(logout_count().await?, 2);

    let t3 = t2 + time::Duration::seconds(2);
    clock.set(t3);
    let session_3 = session_cookie(user_id, t3)?;
    sqlx::query(
        r#"UPDATE "User" SET "sessionsValidFrom" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid"#,
    )
    .bind(user_id.to_string())
    .bind(ms_of(t3)? + 1)
    .execute(&pool)
    .await?;
    let (st, cookies, _) = send_req(
        &app,
        Request::post("/api/auth/logout")
            .header(header::COOKIE, &session_3)
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(cookies.iter().any(|c| c.starts_with("session=;")));
    assert_eq!(logout_count().await?, 2);

    let t4 = t3 + time::Duration::seconds(2);
    clock.set(t4);
    let session_4 = session_cookie(user_id, t4)?;
    sqlx::query(
        r#"UPDATE "User" SET "sessionsValidFrom" = NULL, "lockedAt" = now() WHERE id = $1::text::uuid"#,
    )
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;
    let (st, cookies, _) = send_req(
        &app,
        Request::post("/api/auth/logout")
            .header(header::COOKIE, &session_4)
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(cookies.iter().any(|c| c.starts_with("session=;")));
    assert_eq!(logout_count().await?, 2);

    sqlx::query(
        r#"UPDATE "User" SET "lockedAt" = NULL, "deletedAt" = now() WHERE id = $1::text::uuid"#,
    )
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;
    let (st, cookies, _) = send_req(
        &app,
        Request::post("/api/auth/logout")
            .header(header::COOKIE, &session_4)
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(cookies.iter().any(|c| c.starts_with("session=;")));
    assert_eq!(logout_count().await?, 2);

    let ghost_cookie = session_cookie(Uuid::now_v7(), t4)?;
    let (st, cookies, _) = send_req(
        &app,
        Request::post("/api/auth/logout")
            .header(header::COOKIE, &ghost_cookie)
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(cookies.iter().any(|c| c.starts_with("session=;")));
    let total_logouts: i64 =
        sqlx::query_scalar(r#"SELECT count(*) FROM "AuthEvent" WHERE kind = 'LOGOUT'"#)
            .fetch_one(&pool)
            .await?;
    assert_eq!(total_logouts, 2);

    Ok(())
}

#[tokio::test]
async fn ac_export_user_redacts_non_app_booking_customer_fields() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let pool = main_pool(&db_url(), 2)?;
    clean_tables(&pool).await?;

    let owner_id = Uuid::now_v7();
    let venue_id = Uuid::now_v7();
    let court_id = Uuid::now_v7();
    let app_booking_id = Uuid::now_v7();
    let phone_booking_id = Uuid::now_v7();

    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, role)
           VALUES ($1::text::uuid, 'Owner', '0906666666', 'OWNER'::"Role")"#,
    )
    .bind(owner_id.to_string())
    .execute(&pool)
    .await?;
    sqlx::query(
        r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'V', 'Addr', '0906666666', 360, 1380)"#,
    )
    .bind(venue_id.to_string())
    .bind(owner_id.to_string())
    .execute(&pool)
    .await?;
    sqlx::query(
        r#"INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak")
           VALUES ($1::text::uuid, $2::text::uuid, 'C1', 'BADMINTON', 100000, 120000)"#,
    )
    .bind(court_id.to_string())
    .bind(venue_id.to_string())
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "customerName", "customerPhone", "priceTotal")
           VALUES ($1::text::uuid, $2::text::uuid, now() + interval '1 day', now() + interval '1 day 1 hour', 'CONFIRMED', 'APP', $3::text::uuid, 'App Name', '0901111111', 100000),
                  ($4::text::uuid, $2::text::uuid, now() + interval '2 days', now() + interval '2 days 1 hour', 'CONFIRMED', 'PHONE', $3::text::uuid, 'Third Party', '0999888777', 100000)"#,
    )
    .bind(app_booking_id.to_string())
    .bind(court_id.to_string())
    .bind(owner_id.to_string())
    .bind(phone_booking_id.to_string())
    .execute(&pool)
    .await?;

    let exported = export_user(&pool, &SystemClock, owner_id, "DPO", "DSAR")
        .await
        .map_err(|err| format!("{err:?}"))?;
    let json = serde_json::to_string(&exported)?;
    assert!(!json.contains("Third Party"));
    assert!(!json.contains("0999888777"));

    let app_b = exported
        .bookings
        .iter()
        .find(|b| b.id == app_booking_id)
        .ok_or("missing APP booking")?;
    assert_eq!(app_b.customer_name.as_deref(), Some("App Name"));
    assert_eq!(app_b.customer_phone.as_deref(), Some("0901111111"));

    let phone_b = exported
        .bookings
        .iter()
        .find(|b| b.id == phone_booking_id)
        .ok_or("missing PHONE booking")?;
    assert_eq!(phone_b.customer_name, None);
    assert_eq!(phone_b.customer_phone, None);

    Ok(())
}

#[tokio::test]
async fn ac_data_request_trigger_blocks_update_and_young_delete_and_purge_deletes_old() -> TestResult
{
    let _guard = DB_LOCK.lock().await;
    let pool = main_pool(&db_url(), 2)?;
    clean_tables(&pool).await?;

    let user_id = Uuid::now_v7();
    let young_id = Uuid::now_v7();
    let old_id = Uuid::now_v7();

    sqlx::query(
        r#"INSERT INTO "DataRequest" (id, "userId", requester, basis, "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'DPO', 'young', now() - interval '35 months'),
                  ($3::text::uuid, $2::text::uuid, 'DPO', 'old', now() - interval '37 months')"#,
    )
    .bind(young_id.to_string())
    .bind(user_id.to_string())
    .bind(old_id.to_string())
    .execute(&pool)
    .await?;

    let upd =
        sqlx::query(r#"UPDATE "DataRequest" SET requester = 'other' WHERE id = $1::text::uuid"#)
            .bind(old_id.to_string())
            .execute(&pool)
            .await;
    assert!(upd.is_err());

    let del_young = sqlx::query(r#"DELETE FROM "DataRequest" WHERE id = $1::text::uuid"#)
        .bind(young_id.to_string())
        .execute(&pool)
        .await;
    assert!(del_young.is_err());

    let summary = purge_expired(&pool, &SystemClock)
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert_eq!(summary.data_request, 1);

    let remaining: Vec<String> = sqlx::query_scalar(r#"SELECT id::text FROM "DataRequest""#)
        .fetch_all(&pool)
        .await?;
    assert_eq!(remaining, vec![young_id.to_string()]);
    Ok(())
}

#[tokio::test]
async fn ac_logout_deduplicates_by_session_issued_at_equality_not_order() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let url = db_url();
    let pool = main_pool(&url, 4)?;
    clean_tables(&pool).await?;

    let start = OffsetDateTime::now_utc();
    let clock = Arc::new(FixedClock::new(start));
    let app = build_router(AppState::new(
        pool.clone(),
        health_pool(&url, 1)?,
        clock.clone(),
    ));

    let user_id = Uuid::now_v7();
    let pw_hash = Passwords::new()
        .hash(PASSWORD)
        .await
        .map_err(|_| "hash failed")?;
    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, "consentAt", "consentVersion")
           VALUES ($1::text::uuid, 'An', '0901234567', $2, 'USER'::"Role", now(), '2026-12-03')"#,
    )
    .bind(user_id.to_string())
    .bind(&pw_hash)
    .execute(&pool)
    .await?;

    let issued_1 = start;
    let issued_2 = start + time::Duration::seconds(10);
    let session_1 = session_cookie(user_id, issued_1)?;
    let session_2 = session_cookie(user_id, issued_2)?;

    clock.set(start + time::Duration::seconds(20));
    let (st, _, _) = send_req(
        &app,
        Request::post("/api/auth/logout")
            .header(header::COOKIE, &session_2)
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(st, StatusCode::NO_CONTENT);

    clock.set(start + time::Duration::seconds(30));
    for _ in 0..2 {
        let (st, _, _) = send_req(
            &app,
            Request::post("/api/auth/logout")
                .header(header::COOKIE, &session_1)
                .body(Body::empty())?,
        )
        .await?;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }

    let (st, _, _) = send_req(
        &app,
        Request::post("/api/auth/logout")
            .header(header::COOKIE, &session_2)
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let rows: Vec<(Option<i64>,)> = sqlx::query_as(
        r#"SELECT (EXTRACT(EPOCH FROM "sessionIssuedAt") * 1000)::bigint
           FROM "AuthEvent"
           WHERE "userId" = $1::text::uuid AND kind = 'LOGOUT'
           ORDER BY at ASC"#,
    )
    .bind(user_id.to_string())
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        rows,
        vec![(Some(ms_of(issued_2)?),), (Some(ms_of(issued_1)?),)]
    );
    Ok(())
}

#[tokio::test]
async fn ac_retention_purge_deletes_expired_oauth_connections_and_refresh_tokens() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let pool = main_pool(&db_url(), 2)?;
    clean_tables(&pool).await?;

    let user_id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash")
           VALUES ($1::text::uuid, 'User', '0904444444', 'hash')"#,
    )
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    let live_conn = Uuid::now_v7();
    let old_conn = Uuid::now_v7();
    let revoked_conn = Uuid::now_v7();
    let expired_conn = Uuid::now_v7();

    sqlx::query(
        r#"INSERT INTO "OAuthConnection" (id, "userId", "clientId", "clientName", scope, "accessTokenHash", "accessExpiresAt", "refreshTokenHash", "refreshExpiresAt", "revokedAt", "createdAt")
           VALUES ($1::text::uuid, $5::text::uuid, 'https://c.example', 'C', 'READ', repeat('1', 64), now() + interval '1 hour', repeat('2', 64), now() + interval '10 days', NULL, now() - interval '10 days'),
                  ($2::text::uuid, $5::text::uuid, 'https://c.example', 'C', 'READ', repeat('3', 64), now() + interval '1 hour', repeat('4', 64), now() + interval '10 days', NULL, now() - interval '91 days'),
                  ($3::text::uuid, $5::text::uuid, 'https://c.example', 'C', 'READ', repeat('5', 64), now() + interval '1 hour', repeat('6', 64), now() + interval '10 days', now() - interval '2 days', now() - interval '5 days'),
                  ($4::text::uuid, $5::text::uuid, 'https://c.example', 'C', 'READ', repeat('7', 64), now() - interval '2 days', repeat('8', 64), now() - interval '2 days', NULL, now() - interval '40 days')"#,
    )
    .bind(live_conn.to_string())
    .bind(old_conn.to_string())
    .bind(revoked_conn.to_string())
    .bind(expired_conn.to_string())
    .bind(user_id.to_string())
    .execute(&pool)
    .await?;

    for (idx, conn_id) in [live_conn, old_conn, revoked_conn, expired_conn]
        .into_iter()
        .enumerate()
    {
        sqlx::query(
            r#"INSERT INTO "OAuthRefreshToken" (id, "connectionId", "tokenHash", "rotatedAt")
               VALUES ($1::text::uuid, $2::text::uuid, repeat($3, 64), now() - interval '10 days')"#,
        )
        .bind(Uuid::now_v7().to_string())
        .bind(conn_id.to_string())
        .bind(char::from(b'a' + u8::try_from(idx)?).to_string())
        .execute(&pool)
        .await?;
    }

    let summary = purge_expired(&pool, &SystemClock)
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert_eq!(summary.oauth_connection, 3);

    let remaining_conns: Vec<String> =
        sqlx::query_scalar(r#"SELECT id::text FROM "OAuthConnection""#)
            .fetch_all(&pool)
            .await?;
    assert_eq!(remaining_conns, vec![live_conn.to_string()]);

    let remaining_tokens: Vec<String> =
        sqlx::query_scalar(r#"SELECT "connectionId"::text FROM "OAuthRefreshToken""#)
            .fetch_all(&pool)
            .await?;
    assert_eq!(remaining_tokens, vec![live_conn.to_string()]);
    Ok(())
}

#[tokio::test]
async fn ac_data_request_purge_clamps_each_timestamp_before_subtracting_36_months() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let pool = main_pool(&db_url(), 2)?;
    clean_tables(&pool).await?;

    let user_id = Uuid::now_v7();
    let young_id = Uuid::now_v7();
    let old_id = Uuid::now_v7();

    sqlx::query(
        r#"INSERT INTO "DataRequest" (id, "userId", requester, basis, "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'DPO', 'young', now() - interval '35 months'),
                  ($3::text::uuid, $2::text::uuid, 'DPO', 'old', now() - interval '37 months')"#,
    )
    .bind(young_id.to_string())
    .bind(user_id.to_string())
    .bind(old_id.to_string())
    .execute(&pool)
    .await?;

    let future_clock = FixedClock::new(OffsetDateTime::now_utc() + time::Duration::days(365));
    let summary = purge_expired(&pool, &future_clock)
        .await
        .map_err(|err| format!("{err:?}"))?;
    assert_eq!(summary.data_request, 1);

    let remaining: Vec<String> = sqlx::query_scalar(r#"SELECT id::text FROM "DataRequest""#)
        .fetch_all(&pool)
        .await?;
    assert_eq!(remaining, vec![young_id.to_string()]);
    Ok(())
}
