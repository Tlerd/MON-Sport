mod common;

use axum::http::StatusCode;
use common::{DB_LOCK, Harness, MISSING, Reply, TestResult, at, message};
use serde_json::json;
use uuid::Uuid;

struct World {
    h: Harness,
    admin: Uuid,
    binh: Uuid,
    an: Uuid,
    staff: Uuid,
    a1: Uuid,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-11-20T10:00:00+07:00")?).await?;
    let admin = h.user("admin", "0900000000", "ADMIN", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let venue = h.venue(binh, "Cầu lông A", "0911111111", 360, 1380).await?;
    let staff = h
        .user("Nhân viên", "0901234569", "STAFF", Some(venue))
        .await?;
    let a1 = h.court(venue, "Sân 1", 80_000, 120_000).await?;
    Ok(World {
        h,
        admin,
        binh,
        an,
        staff,
        a1,
    })
}

async fn seed_booking(w: &World, who: Uuid, start: &str, end: &str) -> TestResult<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::timestamptz, $4::timestamptz, 'PENDING'::"BookingStatus", 'APP'::"BookingSource", $5::text::uuid, 80000, '2026-11-20T08:00:00+07:00'::timestamptz)"#,
    )
    .bind(id.to_string())
    .bind(w.a1.to_string())
    .bind(start)
    .bind(end)
    .bind(who.to_string())
    .execute(&w.h.pool)
    .await?;
    Ok(id)
}

async fn seed_notif(
    w: &World,
    user_id: Uuid,
    kind: &str,
    booking_id: Uuid,
    read_at: Option<&str>,
    created_at: &str,
) -> TestResult<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Notification" (id, "userId", type, "bookingId", "readAt", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::"NotificationType", $4::text::uuid, $5::timestamptz, $6::timestamptz)"#,
    )
    .bind(id.to_string())
    .bind(user_id.to_string())
    .bind(kind)
    .bind(booking_id.to_string())
    .bind(read_at)
    .bind(created_at)
    .execute(&w.h.pool)
    .await?;
    Ok(id)
}

async fn list(w: &World, who: Option<Uuid>) -> TestResult<Reply> {
    w.h.call("GET", "/api/notifications", who, None).await
}

async fn read_one(w: &World, who: Option<Uuid>, id: &str) -> TestResult<Reply> {
    w.h.call("POST", &format!("/api/notifications/{id}/read"), who, None)
        .await
}

async fn read_all(w: &World, who: Option<Uuid>) -> TestResult<Reply> {
    w.h.call("POST", "/api/notifications/read-all", who, None)
        .await
}

#[tokio::test]
async fn ac_7_lists_notifications_in_vn_time_with_unread_count_and_user_filter() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let b1 = seed_booking(
        &w,
        w.an,
        "2026-11-20T20:00:00+07:00",
        "2026-11-20T21:00:00+07:00",
    )
    .await?;
    let b2 = seed_booking(
        &w,
        w.an,
        "2026-11-20T18:00:00+07:00",
        "2026-11-20T19:00:00+07:00",
    )
    .await?;
    seed_notif(
        &w,
        w.binh,
        "BOOKING_REQUESTED",
        b1,
        None,
        "2026-11-20T10:00:00+07:00",
    )
    .await?;
    seed_notif(
        &w,
        w.binh,
        "BOOKING_REQUESTED",
        b2,
        Some("2026-11-20T09:00:00+07:00"),
        "2026-11-20T08:30:00+07:00",
    )
    .await?;
    seed_notif(
        &w,
        w.an,
        "BOOKING_CONFIRMED",
        b1,
        None,
        "2026-11-20T09:30:00+07:00",
    )
    .await?;

    let binh = list(&w, Some(w.binh)).await?;
    assert_eq!(binh.status, StatusCode::OK);
    assert_eq!(binh.body["unreadCount"], 1);
    assert_eq!(binh.body["items"].as_array().map(Vec::len), Some(2));
    assert_eq!(binh.body["items"][0]["title"], "Yêu cầu đặt sân mới");
    assert_eq!(
        binh.body["items"][0]["message"],
        "Có yêu cầu đặt sân tại Cầu lông A - Sân 1 khung 20:00 - 21:00 ngày 20/11/2026."
    );
    assert_eq!(binh.body["items"][0]["venueName"], "Cầu lông A");
    assert_eq!(binh.body["items"][0]["courtName"], "Sân 1");
    assert_eq!(binh.body["items"][0]["readAt"], json!(null));
    assert_eq!(binh.body["items"][0]["matchId"], json!(null));
    assert!(!binh.body["items"][1]["readAt"].is_null());

    let an = list(&w, Some(w.an)).await?;
    assert_eq!(an.status, StatusCode::OK);
    assert_eq!(an.body["unreadCount"], 1);
    assert_eq!(
        an.body["items"][0]["title"],
        "Yêu cầu đặt sân đã được xác nhận"
    );

    assert_eq!(list(&w, Some(w.admin)).await?.status, StatusCode::OK);
    assert_eq!(list(&w, Some(w.staff)).await?.status, StatusCode::FORBIDDEN);
    assert_eq!(list(&w, None).await?.status, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[tokio::test]
async fn ac_8_mark_as_read_is_idempotent_and_enforces_ownership() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let b1 = seed_booking(
        &w,
        w.an,
        "2026-11-20T20:00:00+07:00",
        "2026-11-20T21:00:00+07:00",
    )
    .await?;
    let n_an = seed_notif(
        &w,
        w.an,
        "BOOKING_CONFIRMED",
        b1,
        None,
        "2026-11-20T09:30:00+07:00",
    )
    .await?;
    let n_binh = seed_notif(
        &w,
        w.binh,
        "BOOKING_REQUESTED",
        b1,
        None,
        "2026-11-20T09:30:00+07:00",
    )
    .await?;

    let first = read_one(&w, Some(w.an), &n_an.to_string()).await?;
    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(first.body["id"], json!(n_an));
    assert_eq!(first.body["readAt"], "2026-11-20T03:00:00.000Z");

    w.h.clock.set(at("2026-11-20T11:00:00+07:00")?);
    let second = read_one(&w, Some(w.an), &n_an.to_string()).await?;
    assert_eq!(second.status, StatusCode::OK);
    assert_eq!(second.body["readAt"], first.body["readAt"]);

    let other = read_one(&w, Some(w.an), &n_binh.to_string()).await?;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    assert_eq!(message(&other), "Không tìm thấy thông báo");

    assert_eq!(
        read_one(&w, Some(w.an), MISSING).await?.status,
        StatusCode::NOT_FOUND
    );
    let bad = read_one(&w, Some(w.an), "not-a-uuid").await?;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&bad), "Dữ liệu không hợp lệ");
    assert_eq!(
        read_one(&w, Some(w.staff), &n_an.to_string()).await?.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        read_one(&w, None, &n_an.to_string()).await?.status,
        StatusCode::UNAUTHORIZED
    );
    Ok(())
}

#[tokio::test]
async fn ac_9_mark_all_as_read_marks_all_unread_of_user() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let b1 = seed_booking(
        &w,
        w.an,
        "2026-11-20T20:00:00+07:00",
        "2026-11-20T21:00:00+07:00",
    )
    .await?;
    for _ in 0..3 {
        seed_notif(
            &w,
            w.binh,
            "BOOKING_REQUESTED",
            b1,
            None,
            "2026-11-20T09:30:00+07:00",
        )
        .await?;
    }
    seed_notif(
        &w,
        w.an,
        "BOOKING_CONFIRMED",
        b1,
        None,
        "2026-11-20T09:30:00+07:00",
    )
    .await?;

    let res = read_all(&w, Some(w.binh)).await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["count"], 3);
    let after_binh = list(&w, Some(w.binh)).await?;
    assert_eq!(after_binh.body["unreadCount"], 0);
    let after_an = list(&w, Some(w.an)).await?;
    assert_eq!(after_an.body["unreadCount"], 1);
    assert_eq!(
        read_all(&w, Some(w.staff)).await?.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(read_all(&w, None).await?.status, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[tokio::test]
async fn ac_24_list_holds_50_newest_and_unread_count_counts_all() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let b1 = seed_booking(
        &w,
        w.an,
        "2026-11-20T20:00:00+07:00",
        "2026-11-20T21:00:00+07:00",
    )
    .await?;
    for i in 0..52 {
        let id = Uuid::now_v7();
        let read_at = (i == 0).then_some("2026-11-20T09:30:00+07:00");
        sqlx::query(
            r#"INSERT INTO "Notification" (id, "userId", type, "bookingId", "readAt", "createdAt")
               VALUES ($1::text::uuid, $2::text::uuid, 'BOOKING_REQUESTED'::"NotificationType", $3::text::uuid,
                       $4::timestamptz, '2026-11-20T09:00:00+07:00'::timestamptz + $5::int * interval '1 minute')"#,
        )
        .bind(id.to_string())
        .bind(w.binh.to_string())
        .bind(b1.to_string())
        .bind(read_at)
        .bind(i)
        .execute(&w.h.pool)
        .await?;
    }

    let got = list(&w, Some(w.binh)).await?;
    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(got.body["items"].as_array().map(Vec::len), Some(50));
    assert_eq!(got.body["unreadCount"], 51);
    assert_eq!(
        got.body["items"][0]["createdAt"],
        "2026-11-20T02:51:00.000Z"
    );
    assert_eq!(
        got.body["items"][49]["createdAt"],
        "2026-11-20T02:02:00.000Z"
    );
    Ok(())
}
