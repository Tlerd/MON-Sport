mod common;

use axum::http::StatusCode;
use common::{
    DB_LOCK, Harness, Reply, TestResult, at, message, ms_of, send_owned, session_cookie,
    wait_blocked_by,
};
use monsport_api::modules::database::Clock;
use serde_json::{Value, json};
use tokio::task::JoinSet;
use uuid::Uuid;

const LOCKED_TEXT: &str = "Tài khoản đã bị khóa. Liên hệ admin của MONSPORT";

struct World {
    h: Harness,
    admin: Uuid,
    binh: Uuid,
    dung: Uuid,
    an: Uuid,
    venue_binh: Uuid,
    venue_dung: Uuid,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-11-12T10:00:00+07:00")?).await?;
    let admin = h.user("admin", "0900000000", "ADMIN", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let dung = h.user("Dũng", "0912345679", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let venue_binh = h
        .venue(binh, "Sân Bình Thạnh", "0912345678", 360, 1380)
        .await?;
    let venue_dung = h.venue(dung, "Sân Quận 7", "0912345679", 360, 1380).await?;
    Ok(World {
        h,
        admin,
        binh,
        dung,
        an,
        venue_binh,
        venue_dung,
    })
}

fn staff_body(name: &str, phone: &str) -> Value {
    json!({ "name": name, "phone": phone, "password": "secure-password-1", "consent": true })
}

async fn create(w: &World, owner: Uuid, venue: Uuid, name: &str, phone: &str) -> TestResult<Reply> {
    w.h.call(
        "POST",
        &format!("/api/owner/venues/{venue}/staff"),
        Some(owner),
        Some(staff_body(name, phone)),
    )
    .await
}

fn id_of(reply: &Reply) -> TestResult<Uuid> {
    Ok(Uuid::parse_str(reply.body["id"].as_str().ok_or("id")?)?)
}

async fn login(w: &World, phone: &str) -> TestResult<Reply> {
    w.h.call(
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "phone": phone, "password": "secure-password-1" })),
    )
    .await
}

#[tokio::test]
async fn ac_2_creates_staff_with_a_hashed_password_and_refuses_a_taken_phone() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = create(&w, w.binh, w.venue_binh, "Nhân viên A", "0988888881").await?;
    assert_eq!(res.status, StatusCode::CREATED);
    assert_eq!(
        res.body,
        json!({ "id": res.body["id"], "name": "Nhân viên A", "phone": "0988888881", "venueId": w.venue_binh, "lockedAt": null })
    );
    let row: (String, String, String) = sqlx::query_as(
        r#"SELECT role::text, "staffVenueId"::text, "passwordHash" FROM "User" WHERE phone = '0988888881'"#,
    )
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(row.0, "STAFF");
    assert_eq!(row.1, w.venue_binh.to_string());
    assert!(row.2.starts_with("$argon2id$"));
    let taken = create(&w, w.binh, w.venue_binh, "Trùng", "0988888881").await?;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    assert_eq!(message(&taken), "Số này đã có tài khoản");
    Ok(())
}

#[tokio::test]
async fn ac_2_parallel_creates_with_one_phone_make_one_account() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let cookie = session_cookie(w.binh, w.h.clock.now())?;
    let path = format!("/api/owner/venues/{}/staff", w.venue_binh);
    let mut tasks = JoinSet::new();
    for name in ["Một", "Hai", "Ba"] {
        tasks.spawn(send_owned(
            w.h.app.clone(),
            "POST",
            path.clone(),
            Some(cookie.clone()),
            Some(staff_body(name, "0988888881")),
        ));
    }
    let mut statuses = Vec::new();
    while let Some(joined) = tasks.join_next().await {
        statuses.push(joined??.status.as_u16());
    }
    statuses.sort_unstable();
    assert_eq!(statuses, [201, 409, 409]);
    Ok(())
}

#[tokio::test]
async fn ac_2_validation_texts_and_bad_ids() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/owner/venues/{}/staff", w.venue_binh);
    let good = staff_body("A", "0988888881");
    let cases = [
        ("name", Value::Null, "Tên có từ 1 tới 100 ký tự"),
        (
            "phone",
            json!("09"),
            "Số điện thoại có 10 chữ số và bắt đầu bằng 0",
        ),
        ("password", json!("short"), "Mật khẩu có ít nhất 8 ký tự"),
        (
            "consent",
            json!(false),
            "Bạn cần đồng ý với thông báo bảo vệ dữ liệu cá nhân",
        ),
        ("role", json!("ADMIN"), "Dữ liệu không hợp lệ"),
        (
            "password",
            json!("matkhau123"),
            "Mật khẩu này quá dễ đoán. Hãy chọn mật khẩu khác",
        ),
    ];
    for (key, value, text) in cases {
        let mut body = good.clone();
        body[key] = value;
        let res = w.h.call("POST", &path, Some(w.binh), Some(body)).await?;
        assert_eq!(res.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&res), text);
    }
    for (method, bad) in [
        ("GET", "/api/owner/venues/abc/staff"),
        ("POST", "/api/owner/staff/abc/lock"),
    ] {
        let res = w.h.call(method, bad, Some(w.binh), None).await?;
        assert_eq!(res.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&res), "Dữ liệu không hợp lệ");
    }
    Ok(())
}

#[tokio::test]
async fn ac_3_only_the_owner_of_the_venue_reaches_its_staff() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let made = create(&w, w.binh, w.venue_binh, "Nhân viên B", "0988888882").await?;
    let staff = id_of(&made)?;
    let staff_path = format!("/api/owner/venues/{}/staff", w.venue_binh);
    let routes = [
        (
            "POST",
            staff_path.clone(),
            Some(staff_body("Hack", "0988888883")),
            "Không tìm thấy đơn vị",
        ),
        ("GET", staff_path, None, "Không tìm thấy đơn vị"),
        (
            "POST",
            format!("/api/owner/staff/{staff}/lock"),
            None,
            "Không tìm thấy nhân viên",
        ),
    ];
    for (method, path, body, text) in routes {
        let other = w.h.call(method, &path, Some(w.dung), body.clone()).await?;
        assert_eq!(other.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(message(&other), text);
        for who in [w.an, w.admin, staff] {
            let res = w.h.call(method, &path, Some(who), body.clone()).await?;
            assert_eq!(res.status, StatusCode::FORBIDDEN, "{path}");
        }
        let guest = w.h.call(method, &path, None, body).await?;
        assert_eq!(guest.status, StatusCode::UNAUTHORIZED, "{path}");
    }
    assert_eq!(w.h.user_ms(staff, "lockedAt").await?, None);
    Ok(())
}

#[tokio::test]
async fn ac_4_lists_by_name_and_a_lock_revokes_the_session_and_blocks_login() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    create(&w, w.binh, w.venue_binh, "Vũ", "0988888884").await?;
    let made = create(&w, w.binh, w.venue_binh, "An Staff", "0988888885").await?;
    let staff = id_of(&made)?;
    let path = format!("/api/owner/venues/{}/staff", w.venue_binh);
    let list = w.h.call("GET", &path, Some(w.binh), None).await?;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.body.as_array().map(Vec::len), Some(2));
    assert_eq!(list.body[0]["name"], "An Staff");
    assert_eq!(list.body[1]["name"], "Vũ");

    let old = session_cookie(staff, w.h.clock.now())?;
    let me =
        w.h.call_with_cookie("GET", "/api/auth/me", &old, None)
            .await?;
    assert_eq!(me.body["role"], "STAFF");

    w.h.clock.set(at("2026-11-12T11:00:00+07:00")?);
    let lock = format!("/api/owner/staff/{staff}/lock");
    let locked = w.h.call("POST", &lock, Some(w.binh), None).await?;
    assert_eq!(locked.status, StatusCode::OK);
    assert_eq!(locked.body["lockedAt"], "2026-11-12T04:00:00.000Z");
    let me =
        w.h.call_with_cookie("GET", "/api/auth/me", &old, None)
            .await?;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);
    let refused = login(&w, "0988888885").await?;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    assert_eq!(message(&refused), LOCKED_TEXT);

    let noon = at("2026-11-12T12:00:00+07:00")?;
    w.h.clock.set(noon);
    let again = w.h.call("POST", &lock, Some(w.binh), None).await?;
    assert_eq!(again.body["lockedAt"], "2026-11-12T04:00:00.000Z");
    assert_eq!(
        w.h.user_ms(staff, "sessionsValidFrom").await?,
        Some(ms_of(noon)?)
    );
    Ok(())
}

#[tokio::test]
async fn ac_5_staff_signs_in_with_role_staff() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    create(&w, w.binh, w.venue_binh, "Hoàng", "0988888886").await?;
    let signed = login(&w, "0988888886").await?;
    assert_eq!(signed.status, StatusCode::OK);
    assert_eq!(signed.body["role"], "STAFF");
    let cookie = signed.set_cookie.ok_or("cookie")?;
    let me =
        w.h.call_with_cookie("GET", "/api/auth/me", &cookie, None)
            .await?;
    assert_eq!(me.body["name"], "Hoàng");
    assert!(me.body.get("staffVenueId").is_none());
    Ok(())
}

#[tokio::test]
async fn ac_13_a_new_venue_owner_or_a_locked_owner_locks_the_staff() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let of_binh = id_of(&create(&w, w.binh, w.venue_binh, "Một", "0988888887").await?)?;
    let of_dung = id_of(&create(&w, w.dung, w.venue_dung, "Hai", "0988888888").await?)?;

    let later = at("2026-11-12T11:00:00+07:00")?;
    w.h.clock.set(later);
    let moved =
        w.h.call(
            "PATCH",
            &format!("/api/admin/venues/{}", w.venue_binh),
            Some(w.admin),
            Some(json!({ "ownerId": w.dung })),
        )
        .await?;
    assert_eq!(moved.status, StatusCode::OK);
    let later_ms = Some(ms_of(later)?);
    assert_eq!(w.h.user_ms(of_binh, "lockedAt").await?, later_ms);
    assert_eq!(w.h.user_ms(of_binh, "sessionsValidFrom").await?, later_ms);
    assert_eq!(w.h.user_ms(of_dung, "lockedAt").await?, None);

    let even_later = at("2026-11-12T12:00:00+07:00")?;
    w.h.clock.set(even_later);
    let locked =
        w.h.call(
            "POST",
            &format!("/api/admin/users/{}/lock", w.dung),
            Some(w.admin),
            None,
        )
        .await?;
    assert_eq!(locked.status, StatusCode::OK);
    let even_ms = Some(ms_of(even_later)?);
    assert_eq!(w.h.user_ms(of_dung, "lockedAt").await?, even_ms);
    assert_eq!(w.h.user_ms(of_dung, "sessionsValidFrom").await?, even_ms);
    assert_eq!(w.h.user_ms(of_binh, "lockedAt").await?, later_ms);
    assert_eq!(w.h.user_ms(of_binh, "sessionsValidFrom").await?, even_ms);
    Ok(())
}

async fn create_while_held(w: &World, lock_sql: &str, write_sql: &str, row: Uuid) -> TestResult {
    let mut holder = w.h.pool.begin().await?;
    sqlx::query(lock_sql)
        .bind(row.to_string())
        .execute(&mut *holder)
        .await?;
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *holder)
        .await?;
    let mut tasks = JoinSet::new();
    tasks.spawn(send_owned(
        w.h.app.clone(),
        "POST",
        format!("/api/owner/venues/{}/staff", w.venue_binh),
        Some(session_cookie(w.binh, w.h.clock.now())?),
        Some(staff_body("Chờ khóa", "0988888899")),
    ));
    let waited = wait_blocked_by(&w.h.pool, pid).await?;
    sqlx::query(write_sql)
        .bind(row.to_string())
        .execute(&mut *holder)
        .await?;
    holder.commit().await?;
    let reply = tasks.join_next().await.ok_or("no reply")???;
    assert!(waited);
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let count =
        w.h.count(r#"SELECT count(*) FROM "User" WHERE phone = '0988888899'"#)
            .await?;
    assert_eq!(count, 0);
    Ok(())
}

#[tokio::test]
async fn ac_13_create_waits_for_the_venue_lock_and_sees_the_new_owner() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    create_while_held(
        &w,
        r#"SELECT 1 FROM "Venue" WHERE id = $1::text::uuid FOR UPDATE"#,
        r#"UPDATE "Venue" SET "ownerId" = (SELECT id FROM "User" WHERE phone = '0912345679') WHERE id = $1::text::uuid"#,
        w.venue_binh,
    )
    .await
}

#[tokio::test]
async fn ac_13_create_waits_for_the_owner_lock_and_sees_the_locked_owner() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    create_while_held(
        &w,
        r#"SELECT 1 FROM "User" WHERE id = $1::text::uuid FOR UPDATE"#,
        r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#,
        w.binh,
    )
    .await
}

#[tokio::test]
async fn ac_3_a_new_staff_account_has_no_consent_record() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    create(&w, w.binh, w.venue_binh, "Nhân viên B", "0988888882").await?;
    let count = w
        .h
        .count(r#"SELECT count(*) FROM "User" WHERE phone = '0988888882' AND "consentAt" IS NULL AND "consentVersion" IS NULL"#)
        .await?;
    assert_eq!(count, 1);
    Ok(())
}

#[tokio::test]
async fn ac_2_staff_text_lengths_count_code_points() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/owner/venues/{}/staff", w.venue_binh);
    let mut body = staff_body("A", "0988888881");
    body["password"] = json!("\u{1F600}\u{1F601}\u{1F602}\u{1F603}");
    let short = w.h.call("POST", &path, Some(w.binh), Some(body)).await?;
    assert_eq!(short.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&short), "Mật khẩu có ít nhất 8 ký tự");
    let name = "\u{1F600}".repeat(100);
    let long = create(&w, w.binh, w.venue_binh, &name, "0988888881").await?;
    assert_eq!(long.status, StatusCode::CREATED);
    Ok(())
}

#[tokio::test]
async fn ac_lock_staff_and_venue_reassignment_delete_push_subscriptions() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let s1 = id_of(&create(&w, w.binh, w.venue_binh, "Một", "0988888881").await?)?;
    let s2 = id_of(&create(&w, w.binh, w.venue_binh, "Hai", "0988888882").await?)?;

    for (uid, ep) in [
        (s1, "https://push.example/s1"),
        (s2, "https://push.example/s2"),
        (w.an, "https://push.example/an"),
    ] {
        sqlx::query(
            r#"INSERT INTO "PushSubscription" (id, "userId", endpoint, p256dh, auth)
               VALUES ($1::text::uuid, $2::text::uuid, $3, 'p', 'a')"#,
        )
        .bind(Uuid::now_v7().to_string())
        .bind(uid.to_string())
        .bind(ep)
        .execute(&w.h.pool)
        .await?;
    }

    let lock =
        w.h.call(
            "POST",
            &format!("/api/owner/staff/{s1}/lock"),
            Some(w.binh),
            None,
        )
        .await?;
    assert_eq!(lock.status, StatusCode::OK);
    assert_eq!(
        w.h.count(&format!(
            r#"SELECT count(*) FROM "PushSubscription" WHERE "userId" = '{s1}'"#
        ))
        .await?,
        0
    );
    assert_eq!(
        w.h.count(&format!(
            r#"SELECT count(*) FROM "PushSubscription" WHERE "userId" = '{s2}'"#
        ))
        .await?,
        1
    );

    let moved =
        w.h.call(
            "PATCH",
            &format!("/api/admin/venues/{}", w.venue_binh),
            Some(w.admin),
            Some(json!({ "ownerId": w.dung })),
        )
        .await?;
    assert_eq!(moved.status, StatusCode::OK);
    assert_eq!(
        w.h.count(&format!(
            r#"SELECT count(*) FROM "PushSubscription" WHERE "userId" = '{s2}'"#
        ))
        .await?,
        0
    );
    assert_eq!(
        w.h.count(&format!(
            r#"SELECT count(*) FROM "PushSubscription" WHERE "userId" = '{}'"#,
            w.an
        ))
        .await?,
        1
    );
    Ok(())
}

#[tokio::test]
async fn ac_lock_staff_waits_for_venue_lock_and_sees_new_owner() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let staff = id_of(&create(&w, w.binh, w.venue_binh, "Chờ khóa", "0988888891").await?)?;
    sqlx::query(
        r#"INSERT INTO "PushSubscription" (id, "userId", endpoint, p256dh, auth)
           VALUES ($1::text::uuid, $2::text::uuid, 'https://push.example/wait', 'p', 'a')"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(staff.to_string())
    .execute(&w.h.pool)
    .await?;

    let mut holder = w.h.pool.begin().await?;
    sqlx::query(r#"SELECT 1 FROM "Venue" WHERE id = $1::text::uuid FOR UPDATE"#)
        .bind(w.venue_binh.to_string())
        .execute(&mut *holder)
        .await?;
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *holder)
        .await?;

    let mut tasks = JoinSet::new();
    tasks.spawn(send_owned(
        w.h.app.clone(),
        "POST",
        format!("/api/owner/staff/{staff}/lock"),
        Some(session_cookie(w.binh, w.h.clock.now())?),
        None,
    ));
    let waited = wait_blocked_by(&w.h.pool, pid).await?;
    sqlx::query(r#"UPDATE "Venue" SET "ownerId" = $2::text::uuid WHERE id = $1::text::uuid"#)
        .bind(w.venue_binh.to_string())
        .bind(w.dung.to_string())
        .execute(&mut *holder)
        .await?;
    holder.commit().await?;

    let reply = tasks.join_next().await.ok_or("no reply")???;
    assert!(waited);
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(message(&reply), "Không tìm thấy nhân viên");
    assert_eq!(w.h.user_ms(staff, "lockedAt").await?, None);
    assert_eq!(w.h.user_ms(staff, "sessionsValidFrom").await?, None);
    assert_eq!(
        w.h.count(&format!(
            r#"SELECT count(*) FROM "PushSubscription" WHERE "userId" = '{staff}'"#
        ))
        .await?,
        1
    );
    Ok(())
}
