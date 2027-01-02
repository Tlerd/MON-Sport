mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::extract::{Json, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use common::{DB_LOCK, FixedClock, TestResult, at, db_url};
use monsport_api::config::DEV_SESSION_SECRET;
use monsport_api::modules::auth::session::keyed_digest;
use monsport_api::modules::database::main_pool;
use monsport_api::modules::otp::{EsmsCredentials, OtpConfig, OtpProvider, OtpService, code_hash};
use monsport_api::shared::messages::{MSG_OTP_EXPIRED, MSG_OTP_SEND_FAILED, MSG_OTP_WRONG};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::MutexGuard;

const PHONE: &str = "0901112233";
const PURPOSE: &str = "google_signup";

struct World {
    _lock: MutexGuard<'static, ()>,
    pool: PgPool,
    clock: Arc<FixedClock>,
}

impl World {
    async fn new() -> TestResult<Self> {
        let lock = DB_LOCK.lock().await;
        let pool = main_pool(&db_url(), 8)?;
        sqlx::query(r#"TRUNCATE "PhoneOtp", "AuthThrottle", "DevOtpOutbox""#)
            .execute(&pool)
            .await?;
        let clock = Arc::new(FixedClock::new(at("2026-10-17T10:00:00+07:00")?));
        Ok(Self {
            _lock: lock,
            pool,
            clock,
        })
    }

    fn service(&self, provider: OtpProvider, daily_cap: f64) -> OtpService {
        OtpService::new(
            self.pool.clone(),
            self.clock.clone(),
            Arc::from(DEV_SESSION_SECRET),
            Arc::new(OtpConfig {
                provider,
                daily_cap,
            }),
        )
    }

    fn dev(&self) -> OtpService {
        self.service(OtpProvider::Dev, 200.0)
    }

    fn set_time(&self, text: &str) -> TestResult {
        self.clock.set(at(text)?);
        Ok(())
    }

    async fn sent_codes(&self, phone: &str) -> TestResult<Vec<String>> {
        Ok(sqlx::query_scalar(
            r#"SELECT code::text FROM "DevOtpOutbox" WHERE phone = $1 ORDER BY id"#,
        )
        .bind(phone)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn last_code(&self, phone: &str) -> TestResult<String> {
        Ok(self.sent_codes(phone).await?.pop().ok_or("no code sent")?)
    }

    async fn rows(&self) -> TestResult<Vec<(String, String, i32)>> {
        Ok(
            sqlx::query_as(r#"SELECT "phoneKey", "codeHash"::text, attempts FROM "PhoneOtp""#)
                .fetch_all(&self.pool)
                .await?,
        )
    }

    async fn counters(&self) -> TestResult<Vec<(String, i32)>> {
        Ok(sqlx::query_as(
            r#"SELECT key, count FROM "AuthThrottle" WHERE key NOT LIKE 'write-%' ORDER BY key"#,
        )
        .fetch_all(&self.pool)
        .await?)
    }
}

fn answer<T>(result: Result<T, monsport_api::AppError>) -> TestResult<(StatusCode, Value)> {
    let Err(error) = result else {
        return Err("expected an error".into());
    };
    let status = error.status();
    let body = match error {
        monsport_api::AppError::Http { body, .. } => body,
        monsport_api::AppError::OtpThrottled { retry_after } => {
            json!({ "retryAfter": retry_after })
        }
        other => return Err(format!("unexpected error: {other:?}").into()),
    };
    Ok((status, body))
}

fn wrong_code(right: &str) -> &'static str {
    if right == "000000" {
        "111111"
    } else {
        "000000"
    }
}

#[tokio::test]
async fn ac_25_a_code_is_stored_as_a_keyed_hash_and_never_in_plain_text() -> TestResult {
    let world = World::new().await?;
    assert_eq!(
        world
            .dev()
            .issue(PHONE, PURPOSE)
            .await
            .map_err(|e| format!("{e:?}"))?,
        60
    );

    let code = world.last_code(PHONE).await?;
    assert_eq!(code.len(), 6);
    assert!(code.bytes().all(|b| b.is_ascii_digit()));
    let rows = world.rows().await?;
    let [(phone_key, stored, attempts)] = rows.as_slice() else {
        return Err("expected one row".into());
    };
    assert_eq!(
        Some(phone_key.clone()),
        keyed_digest(DEV_SESSION_SECRET, PHONE)
    );
    assert_eq!(
        Some(stored.clone()),
        code_hash(DEV_SESSION_SECRET, PHONE, &code)
    );
    assert_ne!(stored, &code);
    assert_eq!(*attempts, 0);
    let day = world.counters().await?;
    assert_eq!(day.len(), 2);
    assert!(
        day.iter()
            .all(|(key, count)| *count == 1 && !key.contains(PHONE))
    );
    Ok(())
}

#[tokio::test]
async fn ac_29_a_resend_before_60_seconds_waits_and_keeps_the_old_code() -> TestResult {
    let world = World::new().await?;
    let service = world.dev();
    service
        .issue(PHONE, PURPOSE)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let first = world.last_code(PHONE).await?;

    world.set_time("2026-10-17T10:00:30+07:00")?;
    let (status, body) = answer(service.issue(PHONE, PURPOSE).await)?;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["retryAfter"], 30);
    assert_eq!(world.sent_codes(PHONE).await?.len(), 1);
    service
        .verify_code(PHONE, PURPOSE, &first)
        .await
        .map_err(|e| format!("{e:?}"))?;

    world.set_time("2026-10-17T10:01:01+07:00")?;
    service
        .issue(PHONE, PURPOSE)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let second = world.last_code(PHONE).await?;
    if first != second {
        let (status, body) = answer(service.verify_code(PHONE, PURPOSE, &first).await)?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["message"], MSG_OTP_WRONG);
    }
    Ok(())
}

#[tokio::test]
async fn ac_27_the_fifth_wrong_code_kills_the_code() -> TestResult {
    let world = World::new().await?;
    let service = world.dev();
    service
        .issue(PHONE, PURPOSE)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let code = world.last_code(PHONE).await?;

    for attempt in 1..=5 {
        let (status, body) = answer(service.verify_code(PHONE, PURPOSE, wrong_code(&code)).await)?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body, json!({ "statusCode": 400, "message": MSG_OTP_WRONG }));
        let rows = world.rows().await?;
        if attempt < 5 {
            assert_eq!(rows.first().map(|row| row.2), Some(attempt));
        } else {
            assert!(rows.is_empty());
        }
    }

    let (status, body) = answer(service.verify_code(PHONE, PURPOSE, &code).await)?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["message"], MSG_OTP_EXPIRED);
    Ok(())
}

#[tokio::test]
async fn ac_36_parallel_wrong_codes_never_pass_5_attempts() -> TestResult {
    let world = World::new().await?;
    let service = world.dev();
    service
        .issue(PHONE, PURPOSE)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let code = world.last_code(PHONE).await?;

    let mut tries = tokio::task::JoinSet::new();
    for n in 0..20 {
        let service = service.clone();
        let code = code.clone();
        tries.spawn(async move {
            let guess = format!("{:06}", 200_000 + n);
            guess == code || service.verify_code(PHONE, PURPOSE, &guess).await.is_err()
        });
    }
    while let Some(refused) = tries.join_next().await {
        assert!(refused?);
    }

    let (status, body) = answer(service.verify_code(PHONE, PURPOSE, &code).await)?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["message"], MSG_OTP_EXPIRED);
    Ok(())
}

#[tokio::test]
async fn ac_28_a_code_expires_after_5_minutes() -> TestResult {
    let world = World::new().await?;
    let service = world.dev();
    service
        .issue(PHONE, PURPOSE)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let code = world.last_code(PHONE).await?;

    world.set_time("2026-10-17T10:05:00+07:00")?;
    let (status, body) = answer(service.verify_code(PHONE, PURPOSE, &code).await)?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["message"], MSG_OTP_EXPIRED);
    Ok(())
}

#[tokio::test]
async fn ac_44_the_sixth_code_for_a_phone_in_an_hour_is_refused_and_keeps_the_fifth() -> TestResult
{
    let world = World::new().await?;
    let service = world.dev();
    for minute in 0..5 {
        world.set_time(&format!("2026-10-17T10:{:02}:00+07:00", minute * 2))?;
        service
            .issue(PHONE, PURPOSE)
            .await
            .map_err(|e| format!("{e:?}"))?;
    }
    let fifth = world.last_code(PHONE).await?;

    world.set_time("2026-10-17T10:10:00+07:00")?;
    let (status, body) = answer(service.issue(PHONE, PURPOSE).await)?;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["retryAfter"], 3000);
    assert_eq!(world.sent_codes(PHONE).await?.len(), 5);

    world.set_time("2026-10-17T10:12:59+07:00")?;
    service
        .verify_code(PHONE, PURPOSE, &fifth)
        .await
        .map_err(|e| format!("{e:?}"))?;
    Ok(())
}

#[tokio::test]
async fn ac_47_a_failed_send_removes_the_code_and_gives_back_the_counters() -> TestResult {
    let world = World::new().await?;
    let (status, body) = answer(
        world
            .service(OtpProvider::Unset, 200.0)
            .issue(PHONE, PURPOSE)
            .await,
    )?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body,
        json!({ "statusCode": 503, "message": MSG_OTP_SEND_FAILED })
    );
    assert!(world.rows().await?.is_empty());
    assert!(world.counters().await?.iter().all(|(_, count)| *count == 0));
    Ok(())
}

#[tokio::test]
async fn ac_37_two_parallel_requests_send_one_code() -> TestResult {
    let world = World::new().await?;
    let service = world.dev();
    let (first, second) =
        tokio::join!(service.issue(PHONE, PURPOSE), service.issue(PHONE, PURPOSE));
    let refused = [&first, &second]
        .iter()
        .filter(|result| matches!(result, Err(monsport_api::AppError::OtpThrottled { .. })))
        .count();
    assert_eq!(refused, 1);
    assert!(first.is_ok() || second.is_ok());
    assert_eq!(world.sent_codes(PHONE).await?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn ac_43_the_daily_cap_answers_503_and_sends_nothing() -> TestResult {
    let world = World::new().await?;
    let service = world.service(OtpProvider::Dev, 2.0);
    for phone in ["0901112201", "0901112202"] {
        service
            .issue(phone, PURPOSE)
            .await
            .map_err(|e| format!("{e:?}"))?;
    }
    let (status, body) = answer(service.issue("0901112203", PURPOSE).await)?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["message"], MSG_OTP_SEND_FAILED);
    assert!(world.sent_codes("0901112203").await?.is_empty());
    assert_eq!(world.rows().await?.len(), 2);
    let day: i32 =
        sqlx::query_scalar(r#"SELECT count FROM "AuthThrottle" WHERE key = 'otp-day:2026-10-17'"#)
            .fetch_one(&world.pool)
            .await?;
    assert_eq!(day, 2);
    Ok(())
}

#[tokio::test]
async fn ac_46_a_send_removes_rows_older_than_one_day() -> TestResult {
    let world = World::new().await?;
    sqlx::query(
        r#"INSERT INTO "PhoneOtp" ("phoneKey", purpose, "codeHash", attempts, "sentAt", "expiresAt")
           VALUES ('old', $1, repeat('0', 64), 0, '2026-10-15T03:00:00Z', '2026-10-15T03:00:00Z')"#,
    )
    .bind(PURPOSE)
    .execute(&world.pool)
    .await?;
    sqlx::query(
        r#"INSERT INTO "AuthThrottle" (key, count, "windowStart")
           VALUES ('otp-day:2026-10-15', 10, '2026-10-15T03:00:00Z')"#,
    )
    .execute(&world.pool)
    .await?;

    let service = world.dev();
    let (first, second) = tokio::join!(
        service.issue(PHONE, PURPOSE),
        service.issue("0901112244", PURPOSE)
    );
    assert_eq!(first.map_err(|e| format!("{e:?}"))?, 60);
    assert_eq!(second.map_err(|e| format!("{e:?}"))?, 60);
    assert_eq!(world.rows().await?.len(), 2);
    assert!(
        world
            .counters()
            .await?
            .iter()
            .all(|(key, _)| key != "otp-day:2026-10-15")
    );
    Ok(())
}

#[derive(Clone, Default)]
struct Gateway {
    mode: Arc<AtomicUsize>,
    hits: Arc<AtomicUsize>,
    bodies: Arc<std::sync::Mutex<Vec<Value>>>,
}

async fn gateway(State(state): State<Gateway>, Json(body): Json<Value>) -> impl IntoResponse {
    state.hits.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut bodies) = state.bodies.lock() {
        bodies.push(body);
    }
    let mode = state.mode.load(Ordering::SeqCst);
    let (status, code) = match mode {
        1 => (StatusCode::OK, "99"),
        2 => (StatusCode::INTERNAL_SERVER_ERROR, "100"),
        3 => (StatusCode::TEMPORARY_REDIRECT, "100"),
        _ => (StatusCode::OK, "100"),
    };
    (
        status,
        [(header::LOCATION, "/elsewhere")],
        Json(json!({ "CodeResult": code })),
    )
}

#[tokio::test]
async fn ac_33_the_esms_client_sends_the_gateway_payload_and_follows_no_redirect() -> TestResult {
    let world = World::new().await?;
    let state = Gateway::default();
    let app = Router::new()
        .route("/send", post(gateway))
        .route("/elsewhere", post(gateway))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/send", listener.local_addr()?);
    tokio::spawn(async move { axum::serve(listener, app).await });
    let credentials = EsmsCredentials::new("key", "secret", "MONSPORT").with_endpoint(&url);
    let service = world.service(OtpProvider::Esms(credentials), 200.0);

    service
        .issue(PHONE, PURPOSE)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let sent = state.bodies.lock().map_err(|_| "lock")?.first().cloned();
    let sent = sent.ok_or("nothing sent")?;
    assert_eq!(sent["ApiKey"], "key");
    assert_eq!(sent["SecretKey"], "secret");
    assert_eq!(sent["Brandname"], "MONSPORT");
    assert_eq!(sent["Phone"], PHONE);
    assert_eq!(sent["SmsType"], "2");
    let content = sent["Content"].as_str().ok_or("no content")?;
    let code = content
        .strip_prefix("Ma OTP MONSPORT cua ban la ")
        .ok_or("wrong content")?;
    service
        .verify_code(PHONE, PURPOSE, code)
        .await
        .map_err(|e| format!("{e:?}"))?;

    for (mode, phone) in [(1, "0901112241"), (2, "0901112242"), (3, "0901112243")] {
        state.mode.store(mode, Ordering::SeqCst);
        let before = state.hits.load(Ordering::SeqCst);
        let (status, body) = answer(service.issue(phone, PURPOSE).await)?;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "mode {mode}");
        assert_eq!(body["message"], MSG_OTP_SEND_FAILED);
        assert_eq!(state.hits.load(Ordering::SeqCst), before + 1, "mode {mode}");
    }
    assert_eq!(world.rows().await?.len(), 1);
    Ok(())
}
