mod common;

use axum::http::StatusCode;
use common::{DB_LOCK, Harness, MISSING, Reply, TestResult, at, message, ms_of, session_cookie};
use monsport_api::modules::database::Clock;
use serde_json::{Value, json};
use uuid::Uuid;

const LOCKED_TEXT: &str = "Tài khoản đã bị khóa. Liên hệ admin của MONSPORT";

struct World {
    h: Harness,
    admin: Uuid,
    binh: Uuid,
    an: Uuid,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-10-17T10:00:00+07:00")?).await?;
    let admin = h.user("admin", "0900000000", "ADMIN", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    h.user("Dũng", "0912345679", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    Ok(World { h, admin, binh, an })
}

fn giang(phone: &str) -> Value {
    json!({ "name": "Giang", "phone": phone, "password": "san-cau-long-2026" })
}

async fn post(w: &World, path: &str, body: Option<Value>) -> TestResult<Reply> {
    w.h.call("POST", path, Some(w.admin), body).await
}

async fn login(w: &World, phone: &str, password: &str) -> TestResult<Reply> {
    w.h.call(
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "phone": phone, "password": password })),
    )
    .await
}

async fn me(w: &World, cookie: &str) -> TestResult<StatusCode> {
    Ok(w.h
        .call_with_cookie("GET", "/api/auth/me", cookie, None)
        .await?
        .status)
}

#[tokio::test]
async fn ac_7_the_admin_creates_an_owner_who_can_sign_in() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let mut body = giang("0912345681");
    body["role"] = json!("ADMIN");
    let res = post(&w, "/api/admin/owners", Some(body)).await?;
    assert_eq!(res.status, StatusCode::CREATED);
    assert_eq!(
        res.body,
        json!({ "id": res.body["id"], "name": "Giang", "phone": "0912345681", "role": "OWNER", "lockedAt": null, "createdAt": "2026-10-17T03:00:00.000Z" })
    );
    let signed = login(&w, "0912345681", "san-cau-long-2026").await?;
    assert_eq!(signed.status, StatusCode::OK);
    assert_eq!(signed.body["role"], "OWNER");
    Ok(())
}

#[tokio::test]
async fn ac_8_a_taken_phone_gets_409_and_a_weak_password_400() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = post(&w, "/api/admin/owners", Some(giang("0901234567"))).await?;
    assert_eq!(res.status, StatusCode::CONFLICT);
    assert_eq!(message(&res), "Số điện thoại này đã có tài khoản");
    let mut body = giang("0912345681");
    body["password"] = json!("matkhau123");
    let weak = post(&w, "/api/admin/owners", Some(body)).await?;
    assert_eq!(weak.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        message(&weak),
        "Mật khẩu này quá dễ đoán. Hãy chọn mật khẩu khác"
    );
    let bad_id = post(&w, "/api/admin/users/abc/lock", None).await?;
    assert_eq!(bad_id.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&bad_id), "Dữ liệu không hợp lệ");
    Ok(())
}

#[tokio::test]
async fn ac_9_a_locked_account_cannot_sign_in() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = post(&w, &format!("/api/admin/users/{}/lock", w.an), None).await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["lockedAt"], "2026-10-17T03:00:00.000Z");
    let signed = login(&w, "0901234567", common::PASSWORD).await?;
    assert_eq!(signed.status, StatusCode::FORBIDDEN);
    assert_eq!(message(&signed), LOCKED_TEXT);
    Ok(())
}

#[tokio::test]
async fn ac_10_the_old_session_of_a_locked_account_gets_401() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let old = session_cookie(w.an, w.h.clock.now())?;
    assert_eq!(me(&w, &old).await?, StatusCode::OK);
    post(&w, &format!("/api/admin/users/{}/lock", w.an), None).await?;
    assert_eq!(me(&w, &old).await?, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[tokio::test]
async fn ac_11_an_unlock_restores_login_and_revokes_older_sessions() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let old = session_cookie(w.an, at("2026-10-17T09:00:00+07:00")?)?;
    let unlock = format!("/api/admin/users/{}/unlock", w.an);
    post(&w, &unlock, None).await?;
    assert_eq!(w.h.user_ms(w.an, "sessionsValidFrom").await?, None);
    assert_eq!(me(&w, &old).await?, StatusCode::OK);
    post(&w, &format!("/api/admin/users/{}/lock", w.an), None).await?;
    let later = at("2026-10-17T10:05:00+07:00")?;
    w.h.clock.set(later);
    let res = post(&w, &unlock, None).await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["lockedAt"], Value::Null);
    assert_eq!(
        w.h.user_ms(w.an, "sessionsValidFrom").await?,
        Some(ms_of(later)?)
    );
    assert_eq!(me(&w, &old).await?, StatusCode::UNAUTHORIZED);
    let signed = login(&w, "0901234567", common::PASSWORD).await?;
    assert_eq!(signed.status, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn ac_12_the_admin_cannot_lock_an_admin() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = post(&w, &format!("/api/admin/users/{}/lock", w.admin), None).await?;
    assert_eq!(res.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&res), "Không khóa được tài khoản admin");
    assert_eq!(w.h.user_ms(w.admin, "lockedAt").await?, None);
    Ok(())
}

#[tokio::test]
async fn ac_13_only_the_admin_reaches_the_account_routes() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let routes = [
        (
            "POST",
            "/api/admin/owners".to_owned(),
            Some(giang("0912345681")),
        ),
        ("GET", "/api/admin/owners".to_owned(), None),
        (
            "POST",
            "/api/admin/users/search".to_owned(),
            Some(json!({ "phone": "0901234567" })),
        ),
        ("POST", format!("/api/admin/users/{}/lock", w.an), None),
        ("POST", format!("/api/admin/users/{}/unlock", w.an), None),
    ];
    for (method, path, body) in routes {
        for who in [w.binh, w.an] {
            let res = w.h.call(method, &path, Some(who), body.clone()).await?;
            assert_eq!(res.status, StatusCode::FORBIDDEN, "{path}");
        }
        let guest = w.h.call(method, &path, None, body).await?;
        assert_eq!(guest.status, StatusCode::UNAUTHORIZED, "{path}");
    }
    let changed =
        w.h.count(
            r#"SELECT count(*) FROM "User" WHERE "lockedAt" IS NOT NULL OR phone = '0912345681'"#,
        )
        .await?;
    assert_eq!(changed, 0);
    Ok(())
}

#[tokio::test]
async fn ac_14_lists_owners_and_finds_one_phone_without_password_hashes() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let owners =
        w.h.call("GET", "/api/admin/owners", Some(w.admin), None)
            .await?;
    assert_eq!(owners.status, StatusCode::OK);
    assert_eq!(owners.body[0]["name"], "Bình");
    assert_eq!(owners.body[1]["name"], "Dũng");
    assert_eq!(owners.body.as_array().map(Vec::len), Some(2));
    let search = "/api/admin/users/search";
    let found = post(&w, search, Some(json!({ "phone": "0901234567" }))).await?;
    assert_eq!(found.status, StatusCode::OK);
    assert_eq!(found.body[0]["id"], json!(w.an));
    assert_eq!(found.body[0]["role"], "USER");
    let none = post(&w, search, Some(json!({ "phone": "0909999999" }))).await?;
    assert_eq!(none.body, json!([]));
    let bad = post(&w, search, Some(json!({ "phone": "09" }))).await?;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        message(&bad),
        "Số điện thoại có 10 chữ số và bắt đầu bằng 0"
    );
    assert!(!format!("{}{}", owners.body, found.body).contains("passwordHash"));
    Ok(())
}

#[tokio::test]
async fn ac_29_a_second_lock_keeps_the_first_time_and_an_unknown_account_is_404() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let lock = format!("/api/admin/users/{}/lock", w.an);
    post(&w, &lock, None).await?;
    w.h.clock.set(at("2026-10-18T10:00:00+07:00")?);
    let again = post(&w, &lock, None).await?;
    assert_eq!(again.body["lockedAt"], "2026-10-17T03:00:00.000Z");
    for action in ["lock", "unlock"] {
        let res = post(&w, &format!("/api/admin/users/{MISSING}/{action}"), None).await?;
        assert_eq!(res.status, StatusCode::NOT_FOUND);
        assert_eq!(message(&res), "Không tìm thấy tài khoản");
    }
    Ok(())
}

#[tokio::test]
async fn ac_8_owner_text_lengths_count_code_points() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let mut body = giang("0912345681");
    body["password"] = json!("\u{1F600}\u{1F601}\u{1F602}\u{1F603}");
    let short = post(&w, "/api/admin/owners", Some(body)).await?;
    assert_eq!(short.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&short), "Mật khẩu có ít nhất 8 ký tự");
    let mut body = giang("0912345681");
    body["name"] = json!("\u{1F600}".repeat(100));
    let long = post(&w, "/api/admin/owners", Some(body)).await?;
    assert_eq!(long.status, StatusCode::CREATED);
    Ok(())
}

#[tokio::test]
async fn ac_unlock_and_cascade_lock_delete_push_subscriptions() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let venue =
        w.h.venue(w.binh, "Sân Bình", "0912345678", 360, 1380)
            .await?;
    let staff = w.h.user("Nhân viên", "0988888881", "STAFF", None).await?;
    sqlx::query(r#"UPDATE "User" SET "staffVenueId" = $1::text::uuid WHERE id = $2::text::uuid"#)
        .bind(venue.to_string())
        .bind(staff.to_string())
        .execute(&w.h.pool)
        .await?;

    for (user_id, endpoint) in [
        (w.an, "https://push.example/an"),
        (staff, "https://push.example/staff"),
        (w.admin, "https://push.example/keep"),
    ] {
        sqlx::query(
            r#"INSERT INTO "PushSubscription" (id, "userId", endpoint, p256dh, auth)
               VALUES ($1::text::uuid, $2::text::uuid, $3, 'p', 'a')"#,
        )
        .bind(Uuid::now_v7().to_string())
        .bind(user_id.to_string())
        .bind(endpoint)
        .execute(&w.h.pool)
        .await?;
    }

    post(&w, &format!("/api/admin/users/{}/lock", w.an), None).await?;
    let an_subs =
        w.h.count(&format!(
            r#"SELECT count(*) FROM "PushSubscription" WHERE "userId" = '{}'"#,
            w.an
        ))
        .await?;
    assert_eq!(an_subs, 1);

    post(&w, &format!("/api/admin/users/{}/unlock", w.an), None).await?;
    let an_subs_after =
        w.h.count(&format!(
            r#"SELECT count(*) FROM "PushSubscription" WHERE "userId" = '{}'"#,
            w.an
        ))
        .await?;
    assert_eq!(an_subs_after, 0);

    post(&w, &format!("/api/admin/users/{}/lock", w.binh), None).await?;
    let staff_subs =
        w.h.count(&format!(
            r#"SELECT count(*) FROM "PushSubscription" WHERE "userId" = '{}'"#,
            staff
        ))
        .await?;
    assert_eq!(staff_subs, 0);

    let kept =
        w.h.count(r#"SELECT count(*) FROM "PushSubscription""#)
            .await?;
    assert_eq!(kept, 1);
    Ok(())
}
