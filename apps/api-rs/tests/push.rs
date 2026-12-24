mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{DB_LOCK, Harness, TestResult, at, db_url, message, send_on, session_cookie};
use monsport_api::app::{AppState, build_router};
use monsport_api::config::{Config, serves_push};
use monsport_api::modules::database::{Clock, health_pool};
use monsport_api::modules::push::{
    PushSender, PushTarget, PushWorker, SendError, Vapid, WebPushSender, build_request,
};
use sqlx::postgres::PgConnectOptions;
use tokio::sync::watch;
use uuid::Uuid;
use web_push_native::jwt_simple::algorithms::{ECDSAP256PublicKeyLike, ES256KeyPair};
use web_push_native::p256::SecretKey;
use web_push_native::p256::elliptic_curve::rand_core::OsRng;
use web_push_native::p256::elliptic_curve::sec1::ToEncodedPoint;
use web_push_native::{Auth, decrypt};

const AUTH_BYTES: [u8; 16] = [7; 16];

fn encode(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn vapid() -> Vapid {
    let pair = ES256KeyPair::generate();
    Vapid {
        public_key: encode(&pair.public_key().public_key().to_bytes_uncompressed()),
        private_key: encode(&pair.to_bytes()),
        subject: "mailto:test@example.com".to_owned(),
    }
}

fn device_keys() -> (SecretKey, String, String) {
    let secret = SecretKey::random(&mut OsRng);
    let public = encode(secret.public_key().to_encoded_point(false).as_bytes());
    (secret, public, encode(&AUTH_BYTES))
}

fn endpoint(name: &str) -> String {
    format!("https://fcm.googleapis.com/fcm/send/{name}")
}

#[derive(Clone, Default)]
struct Fake {
    calls: Arc<Mutex<Vec<(String, String)>>>,
    answers: Arc<Mutex<HashMap<String, Result<u16, SendError>>>>,
    hangs: Arc<Mutex<Option<Duration>>>,
}

impl Fake {
    fn calls(&self) -> Vec<(String, String)> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }

    fn answer(&self, name: &str, answer: Result<u16, SendError>) {
        if let Ok(mut answers) = self.answers.lock() {
            answers.insert(endpoint(name), answer);
        }
    }

    fn hang(&self, time: Duration) {
        if let Ok(mut hangs) = self.hangs.lock() {
            *hangs = Some(time);
        }
    }
}

impl PushSender for Fake {
    async fn send(
        &self,
        target: &PushTarget,
        payload: &str,
        _vapid: &Vapid,
        _timeout: Duration,
    ) -> Result<u16, SendError> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push((target.endpoint.clone(), payload.to_owned()));
        }
        let hang = self.hangs.lock().ok().and_then(|h| *h);
        if let Some(time) = hang {
            tokio::time::sleep(time).await;
        }
        self.answers
            .lock()
            .ok()
            .and_then(|a| a.get(&target.endpoint).copied())
            .unwrap_or(Ok(201))
    }
}

struct World {
    h: Harness,
    binh: Uuid,
    an: Uuid,
    booking: Uuid,
    fake: Fake,
    worker: Arc<PushWorker<Fake>>,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-11-20T10:00:00+07:00")?).await?;
    sqlx::query(r#"DELETE FROM "PushSubscription""#)
        .execute(&h.pool)
        .await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let venue = h.venue(binh, "Cầu lông A", "0911111111", 360, 1380).await?;
    let court = h.court(venue, "Sân 1", 80_000, 120_000).await?;
    let booking = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, '2026-11-20T20:00:00+07:00', '2026-11-20T21:00:00+07:00', 'PENDING', 'APP', $3::text::uuid, 80000, now())"#,
    )
    .bind(booking.to_string())
    .bind(court.to_string())
    .bind(an.to_string())
    .execute(&h.pool)
    .await?;
    let fake = Fake::default();
    let worker = Arc::new(PushWorker {
        db: h.pool.clone(),
        clock: h.clock.clone() as Arc<dyn Clock>,
        vapid: Arc::new(vapid()),
        sender: fake.clone(),
        timeout: Duration::from_millis(200),
    });
    Ok(World {
        h,
        binh,
        an,
        booking,
        fake,
        worker,
    })
}

async fn device(w: &World, who: Uuid, url: &str) -> TestResult {
    sqlx::query(
        r#"INSERT INTO "PushSubscription" (id, "userId", endpoint, p256dh, auth, "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3, 'p', 'a', now())"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(who.to_string())
    .bind(url)
    .execute(&w.h.pool)
    .await?;
    Ok(())
}

async fn notify(w: &World, who: Uuid) -> TestResult<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Notification" (id, "userId", type, "bookingId", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'BOOKING_REQUESTED', $3::text::uuid, now())"#,
    )
    .bind(id.to_string())
    .bind(who.to_string())
    .bind(w.booking.to_string())
    .execute(&w.h.pool)
    .await?;
    Ok(id)
}

async fn devices(w: &World) -> TestResult<i64> {
    w.h.count(r#"SELECT count(*) FROM "PushSubscription""#)
        .await
}

async fn unpushed(w: &World) -> TestResult<i64> {
    w.h.count(r#"SELECT count(*) FROM "Notification" WHERE "pushedAt" IS NULL"#)
        .await
}

#[tokio::test]
async fn ac_1_the_routes_answer_404_without_vapid_and_give_the_key_with_it() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let off =
        w.h.call("GET", "/api/push/public-key", Some(w.an), None)
            .await?;
    assert_eq!(
        (off.status.as_u16(), message(&off)),
        (404, "Thông báo đẩy chưa bật")
    );
    let post =
        w.h.call("POST", "/api/push/subscriptions", Some(w.an), None)
            .await?;
    assert_eq!(post.status.as_u16(), 404);
    let gone = serde_json::json!({ "endpoint": endpoint("x") });
    let delete =
        w.h.call("DELETE", "/api/push/subscriptions", Some(w.an), Some(gone))
            .await?;
    assert_eq!(delete.status.as_u16(), 204);

    let keys = vapid();
    let public = keys.public_key.clone();
    let mut state = AppState::new(
        w.h.pool.clone(),
        health_pool(&db_url(), 1)?,
        w.h.clock.clone(),
    );
    state.vapid = Some(Arc::new(keys));
    let cookie = session_cookie(w.an, w.h.clock.now())?;
    let reply = send_on(
        build_router(state),
        "GET",
        "/api/push/public-key",
        Some(cookie),
        None,
    )
    .await?;
    assert_eq!(reply.body["publicKey"], public);
    Ok(())
}

#[tokio::test]
async fn ac_6_one_push_to_the_owner_with_the_in_app_text_and_no_phone() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    device(&w, w.an, &endpoint("an")).await?;
    device(&w, w.binh, &endpoint("binh")).await?;
    let id = notify(&w, w.binh).await?;
    w.worker.handle(id).await;
    let calls = w.fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, endpoint("binh"));
    let payload: serde_json::Value = serde_json::from_str(&calls[0].1)?;
    assert_eq!(
        payload,
        serde_json::json!({
            "title": "Yêu cầu đặt sân mới",
            "body": "Có yêu cầu đặt sân tại Cầu lông A - Sân 1 khung 20:00 - 21:00 ngày 20/11/2026.",
            "notificationId": id.to_string(),
        })
    );
    assert_eq!(unpushed(&w).await?, 0);
    Ok(())
}

#[tokio::test]
async fn ac_8_concurrent_handlers_claim_one_notification_once() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    device(&w, w.an, &endpoint("an")).await?;
    let id = notify(&w, w.an).await?;
    tokio::join!(w.worker.handle(id), w.worker.handle(id));
    w.worker.handle(id).await;
    assert_eq!(w.fake.calls().len(), 1);
    Ok(())
}

#[tokio::test]
async fn ac_8_the_listener_sends_on_notify_and_drains_before_it_stops() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    device(&w, w.an, &endpoint("an")).await?;
    w.fake.hang(Duration::from_millis(100));
    let (stop, stopping) = watch::channel(false);
    let options: PgConnectOptions = db_url().parse()?;
    let listener = w.worker.clone().listen(options, stopping);
    let sessions = r#"SELECT count(*) FROM pg_stat_activity
        WHERE application_name = 'monsport-push' AND datname = current_database() AND query ILIKE 'LISTEN%'"#;
    for _ in 0..200 {
        if w.h.count(sessions).await? > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    notify(&w, w.an).await?;
    for _ in 0..200 {
        if !w.fake.calls().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    stop.send(true)?;
    listener.await?;
    assert_eq!(w.fake.calls().len(), 1);
    assert_eq!(unpushed(&w).await?, 0);
    Ok(())
}

#[tokio::test]
async fn ac_9_gone_and_disallowed_devices_are_deleted() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for url in [endpoint("g410"), endpoint("g404"), endpoint("ok")] {
        device(&w, w.an, &url).await?;
    }
    device(&w, w.an, "https://internal.example.com/x").await?;
    device(&w, w.an, "http://169.254.169.254/latest").await?;
    w.fake.answer("g410", Ok(410));
    w.fake.answer("g404", Ok(404));
    let id = notify(&w, w.an).await?;
    w.worker.handle(id).await;
    assert_eq!(w.fake.calls().len(), 3);
    assert_eq!(devices(&w).await?, 1);
    Ok(())
}

#[tokio::test]
async fn ac_10_a_failed_send_keeps_the_device() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for name in ["s500", "net", "bad"] {
        device(&w, w.an, &endpoint(name)).await?;
    }
    w.fake.answer("s500", Ok(500));
    w.fake.answer("net", Err(SendError::Network));
    w.fake.answer("bad", Err(SendError::Invalid));
    let id = notify(&w, w.an).await?;
    w.worker.handle(id).await;
    assert_eq!(devices(&w).await?, 3);
    w.fake.hang(Duration::from_secs(60));
    let second = notify(&w, w.an).await?;
    tokio::time::timeout(Duration::from_secs(5), w.worker.handle(second)).await?;
    assert_eq!(devices(&w).await?, 3);
    Ok(())
}

#[tokio::test]
async fn ac_11_no_device_a_locked_user_and_a_deleted_user_get_no_push() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let id = notify(&w, w.binh).await?;
    w.worker.handle(id).await;
    device(&w, w.an, &endpoint("an")).await?;
    for state in [
        r#""lockedAt" = now(), "deletedAt" = NULL"#,
        r#""lockedAt" = NULL, "deletedAt" = now()"#,
    ] {
        let sql = format!(r#"UPDATE "User" SET {state} WHERE id = $1::text::uuid"#);
        sqlx::query(&sql)
            .bind(w.an.to_string())
            .execute(&w.h.pool)
            .await?;
        let id = notify(&w, w.an).await?;
        w.worker.handle(id).await;
    }
    assert!(w.fake.calls().is_empty());
    Ok(())
}

#[tokio::test]
async fn ac_12_the_request_is_encrypted_for_the_device_and_signed() -> TestResult {
    let (secret, p256dh, auth) = device_keys();
    let target = PushTarget {
        endpoint: endpoint("an"),
        p256dh,
        auth,
    };
    let request = build_request(&target, "xin chào", &vapid()).map_err(|_| "build failed")?;
    let headers = request.headers();
    assert_eq!(headers["ttl"], "3600");
    assert_eq!(headers["urgency"], "high");
    assert_eq!(headers["content-encoding"], "aes128gcm");
    assert!(headers["authorization"].to_str()?.starts_with("vapid "));
    let plain = decrypt(
        request.body().clone(),
        &secret,
        &Auth::clone_from_slice(&AUTH_BYTES),
    )?;
    assert_eq!(plain, "xin chào".as_bytes());
    Ok(())
}

#[tokio::test]
async fn ac_12_the_sender_never_calls_a_disallowed_host_and_refuses_bad_keys() -> TestResult {
    let sender = WebPushSender::new()?;
    let (_, p256dh, auth) = device_keys();
    let mut target = PushTarget {
        endpoint: "https://internal.example.com/x".to_owned(),
        p256dh,
        auth,
    };
    let time = Duration::from_millis(100);
    assert_eq!(sender.send(&target, "p", &vapid(), time).await, Ok(400));
    target.endpoint = endpoint("an");
    target.p256dh = "AAAA".to_owned();
    assert_eq!(
        sender.send(&target, "p", &vapid(), time).await,
        Err(SendError::Invalid)
    );
    Ok(())
}

#[test]
fn ac_12_push_is_off_without_valid_keys_or_when_nestjs_serves_it() -> TestResult {
    let keys = vapid();
    assert!(keys.is_valid());
    let broken = Vapid {
        private_key: "not-a-private-key".to_owned(),
        ..keys
    };
    assert!(!broken.is_valid());
    let env = |name: &str| (name == "DATABASE_URL").then(db_url);
    assert!(Config::from_lookup(env)?.vapid.is_none());
    assert!(serves_push(None));
    assert!(serves_push(Some("/api/push,/api/matches")));
    assert!(!serves_push(Some("/api/matches")));
    Ok(())
}
