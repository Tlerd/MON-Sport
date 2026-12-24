mod common;

use axum::http::StatusCode;
use common::{
    DB_LOCK, Harness, MISSING, Reply, TestResult, at, message, send_owned, session_cookie,
    wait_blocked_by,
};
use monsport_api::modules::database::Clock;
use monsport_api::shared::booking_time::booking_price;
use serde_json::{Value, json};
use tokio::task::JoinSet;
use uuid::Uuid;

struct World {
    h: Harness,
    admin: Uuid,
    binh: Uuid,
    dung: Uuid,
    an: Uuid,
    venue_a: Uuid,
    venue_b: Uuid,
    a1: Uuid,
    b1: Uuid,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-10-17T10:00:00+07:00")?).await?;
    let admin = h.user("admin", "0900000000", "ADMIN", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let dung = h.user("Dũng", "0912345679", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let venue_a = h.venue(binh, "Cầu lông A", "0912345678", 360, 1380).await?;
    let venue_b = h.venue(dung, "Cầu lông B", "0912345679", 360, 1380).await?;
    let a1 = h.court(venue_a, "Sân 1", 80_000, 120_000).await?;
    h.court(venue_a, "Sân 2", 80_000, 120_000).await?;
    let b1 = h.court(venue_b, "Sân 1", 80_000, 120_000).await?;
    Ok(World {
        h,
        admin,
        binh,
        dung,
        an,
        venue_a,
        venue_b,
        a1,
        b1,
    })
}

async fn snapshot(h: &Harness) -> TestResult<String> {
    Ok(sqlx::query_scalar(
        r#"SELECT (SELECT COALESCE(jsonb_agg(to_jsonb(v) ORDER BY v.id), '[]'::jsonb) FROM "Venue" v)::text
               || (SELECT COALESCE(jsonb_agg(to_jsonb(c) ORDER BY c.id), '[]'::jsonb) FROM "Court" c)::text"#,
    )
    .fetch_one(&h.pool)
    .await?)
}

async fn insert_booking(
    w: &World,
    court: Uuid,
    start: &str,
    end: &str,
    status: &str,
    price: i32,
) -> TestResult<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
           VALUES ($1::text::uuid, $2::text::uuid, $3::timestamptz, $4::timestamptz,
                   $5::"BookingStatus", 'APP'::"BookingSource", $6::text::uuid, $7)"#,
    )
    .bind(id.to_string())
    .bind(court.to_string())
    .bind(start)
    .bind(end)
    .bind(status)
    .bind(w.an.to_string())
    .bind(price)
    .execute(&w.h.pool)
    .await?;
    Ok(id)
}

async fn edit_venue(w: &World, who: Option<Uuid>, venue: &str, body: Value) -> TestResult<Reply> {
    w.h.call(
        "PATCH",
        &format!("/api/owner/venues/{venue}"),
        who,
        Some(body),
    )
    .await
}

async fn edit_court(w: &World, who: Option<Uuid>, court: &str, body: Value) -> TestResult<Reply> {
    w.h.call(
        "PATCH",
        &format!("/api/owner/courts/{court}"),
        who,
        Some(body),
    )
    .await
}

#[tokio::test]
async fn ac_1_binh_changes_peak_price_and_public_list_shows_it() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = edit_court(
        &w,
        Some(w.binh),
        &w.a1.to_string(),
        json!({ "pricePeak": 150_000 }),
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(
        res.body,
        json!({ "id": w.a1, "name": "Sân 1", "sport": "BADMINTON", "priceNormal": 80_000, "pricePeak": 150_000 })
    );
    let list = w.h.call("GET", "/api/venues", None, None).await?;
    let courts = &list.body[0]["courts"];
    assert_eq!(list.body[0]["name"], "Cầu lông A");
    assert_eq!(courts[0]["pricePeak"], 150_000);
    assert_eq!(courts[1]["pricePeak"], 120_000);
    Ok(())
}

#[tokio::test]
async fn ac_2_old_booking_keeps_its_price_after_court_edit() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let old = insert_booking(
        &w,
        w.a1,
        "2026-11-20T20:00:00+07:00",
        "2026-11-20T21:00:00+07:00",
        "CONFIRMED",
        120_000,
    )
    .await?;
    let res = edit_court(
        &w,
        Some(w.binh),
        &w.a1.to_string(),
        json!({ "pricePeak": 150_000 }),
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    let stored: i32 =
        sqlx::query_scalar(r#"SELECT "priceTotal" FROM "Booking" WHERE id = $1::text::uuid"#)
            .bind(old.to_string())
            .fetch_one(&w.h.pool)
            .await?;
    assert_eq!(stored, 120_000);
    Ok(())
}

#[tokio::test]
async fn ac_3_new_prices_price_a_booking_across_17h_per_half_hour() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = edit_court(
        &w,
        Some(w.binh),
        &w.a1.to_string(),
        json!({ "priceNormal": 90_000, "pricePeak": 150_000 }),
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    let normal = i32::try_from(res.body["priceNormal"].as_i64().ok_or("priceNormal")?)?;
    let peak = i32::try_from(res.body["pricePeak"].as_i64().ok_or("pricePeak")?)?;
    let price = booking_price(
        at("2026-11-20T16:30:00+07:00")?,
        at("2026-11-20T17:30:00+07:00")?,
        normal,
        peak,
    );
    assert_eq!(price, 45_000 + 75_000);
    Ok(())
}

#[tokio::test]
async fn ac_4_edit_waiting_on_the_court_lock_keeps_the_value_written_under_the_lock() -> TestResult
{
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let mut holder = w.h.pool.begin().await?;
    sqlx::query(r#"SELECT 1 FROM "Court" WHERE id = $1::text::uuid FOR UPDATE"#)
        .bind(w.a1.to_string())
        .execute(&mut *holder)
        .await?;
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *holder)
        .await?;
    let cookie = session_cookie(w.binh, w.h.clock.now())?;
    let mut tasks = JoinSet::new();
    tasks.spawn(send_owned(
        w.h.app.clone(),
        "PATCH",
        format!("/api/owner/courts/{}", w.a1),
        Some(cookie),
        Some(json!({ "priceNormal": 90_000 })),
    ));
    let waited = wait_blocked_by(&w.h.pool, pid).await?;
    sqlx::query(r#"UPDATE "Court" SET "pricePeak" = 150000 WHERE id = $1::text::uuid"#)
        .bind(w.a1.to_string())
        .execute(&mut *holder)
        .await?;
    holder.commit().await?;
    let reply = tasks.join_next().await.ok_or("no reply")???;
    assert!(waited);
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["priceNormal"], 90_000);
    assert_eq!(reply.body["pricePeak"], 150_000);
    Ok(())
}

#[tokio::test]
async fn ac_5_binh_changes_the_opening_hours_and_availability_follows() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = edit_venue(
        &w,
        Some(w.binh),
        &w.venue_a.to_string(),
        json!({ "opensAt": 420, "closesAt": 1320 }),
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["id"], json!(w.venue_a));
    assert_eq!(res.body["name"], "Cầu lông A");
    assert_eq!(res.body["opensAt"], 420);
    assert_eq!(res.body["closesAt"], 1320);
    assert_eq!(res.body["courts"][0]["name"], "Sân 1");
    assert_eq!(res.body["courts"][1]["name"], "Sân 2");
    assert!(res.body.get("ownerId").is_none());
    let keys: Vec<&str> = res
        .body
        .as_object()
        .ok_or("object")?
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys.len(),
        7,
        "venue view has id, name, address, phone, opensAt, closesAt, courts"
    );
    let availability =
        w.h.call(
            "GET",
            &format!("/api/courts/{}/availability?date=2026-11-21", w.a1),
            None,
            None,
        )
        .await?;
    assert_eq!(availability.body["opensAt"], 420);
    assert_eq!(availability.body["closesAt"], 1320);
    Ok(())
}

#[tokio::test]
async fn ac_6_confirmed_booking_outside_new_hours_stays_confirmed_with_its_price() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let booking = insert_booking(
        &w,
        w.a1,
        "2026-11-20T06:00:00+07:00",
        "2026-11-20T07:00:00+07:00",
        "CONFIRMED",
        80_000,
    )
    .await?;
    let res = edit_venue(
        &w,
        Some(w.binh),
        &w.venue_a.to_string(),
        json!({ "opensAt": 420, "closesAt": 1320 }),
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    let row: (String, i32) = sqlx::query_as(
        r#"SELECT status::text, "priceTotal" FROM "Booking" WHERE id = $1::text::uuid"#,
    )
    .bind(booking.to_string())
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(row, ("CONFIRMED".to_owned(), 80_000));
    Ok(())
}

#[tokio::test]
async fn ac_7_closing_not_after_opening_is_refused_also_against_the_stored_opening() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let before = snapshot(&w.h).await?;
    for body in [
        json!({ "opensAt": 1320, "closesAt": 1320 }),
        json!({ "closesAt": 300 }),
    ] {
        let res = edit_venue(&w, Some(w.binh), &w.venue_a.to_string(), body.clone()).await?;
        assert_eq!(res.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(message(&res), "Giờ đóng cửa phải sau giờ mở cửa");
    }
    assert_eq!(snapshot(&w.h).await?, before);
    Ok(())
}

#[tokio::test]
async fn ac_8_hours_off_grid_out_of_range_and_wrong_prices_are_refused_with_their_texts()
-> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let before = snapshot(&w.h).await?;
    let venue = w.venue_a.to_string();
    let court = w.a1.to_string();
    let venue_cases = [
        (json!({ "opensAt": 375 }), "Giờ phải theo bước 30 phút"),
        (
            json!({ "closesAt": 1470 }),
            "Giờ phải trong khoảng 00:00–24:00",
        ),
    ];
    for (body, text) in venue_cases {
        let res = edit_venue(&w, Some(w.binh), &venue, body).await?;
        assert_eq!(res.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&res), text);
    }
    let court_cases = [
        (json!({ "pricePeak": 0 }), "Giá phải lớn hơn 0"),
        (
            json!({ "pricePeak": 10_000_001 }),
            "Giá tối đa 10.000.000đ một giờ",
        ),
        (json!({ "pricePeak": 150_000.5 }), "Dữ liệu không hợp lệ"),
    ];
    for (body, text) in court_cases {
        let res = edit_court(&w, Some(w.binh), &court, body).await?;
        assert_eq!(res.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&res), text);
    }
    assert_eq!(snapshot(&w.h).await?, before);
    Ok(())
}

#[tokio::test]
async fn ac_9_admin_fields_and_empty_bodies_are_refused() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let before = snapshot(&w.h).await?;
    let venue_bodies = [
        json!({ "name": "Cầu lông Z" }),
        json!({ "ownerId": w.dung }),
        json!({ "opensAt": 420, "phone": "0999999999" }),
        json!({}),
    ];
    for body in venue_bodies {
        let res = edit_venue(&w, Some(w.binh), &w.venue_a.to_string(), body).await?;
        assert_eq!(res.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&res), "Dữ liệu không hợp lệ");
    }
    for body in [
        json!({ "name": "Sân 9" }),
        json!({ "sport": "FOOTBALL" }),
        json!({}),
    ] {
        let res = edit_court(&w, Some(w.binh), &w.a1.to_string(), body).await?;
        assert_eq!(res.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&res), "Dữ liệu không hợp lệ");
    }
    assert_eq!(snapshot(&w.h).await?, before);
    Ok(())
}

#[tokio::test]
async fn ac_10_binh_cannot_edit_the_venue_or_court_of_dung_or_one_that_does_not_exist() -> TestResult
{
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let before = snapshot(&w.h).await?;
    for venue in [w.venue_b.to_string(), MISSING.to_owned()] {
        let res = edit_venue(&w, Some(w.binh), &venue, json!({ "opensAt": 420 })).await?;
        assert_eq!(res.status, StatusCode::NOT_FOUND);
        assert_eq!(message(&res), "Không tìm thấy đơn vị");
    }
    for court in [w.b1.to_string(), MISSING.to_owned()] {
        let res = edit_court(&w, Some(w.binh), &court, json!({ "pricePeak": 150_000 })).await?;
        assert_eq!(res.status, StatusCode::NOT_FOUND);
        assert_eq!(message(&res), "Không tìm thấy sân");
    }
    let bad_venue = edit_venue(&w, Some(w.binh), "abc", json!({ "opensAt": 420 })).await?;
    assert_eq!(bad_venue.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&bad_venue), "Dữ liệu không hợp lệ");
    let bad_court = edit_court(&w, Some(w.binh), "abc", json!({ "pricePeak": 150_000 })).await?;
    assert_eq!(bad_court.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&bad_court), "Dữ liệu không hợp lệ");
    assert_eq!(snapshot(&w.h).await?, before);
    Ok(())
}

#[tokio::test]
async fn ac_11_after_the_admin_moves_a_venue_to_dung_only_dung_edits_it() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let moved =
        w.h.call(
            "PATCH",
            &format!("/api/admin/venues/{}", w.venue_a),
            Some(w.admin),
            Some(json!({ "ownerId": w.dung })),
        )
        .await?;
    assert_eq!(moved.status, StatusCode::OK);
    let venue = w.venue_a.to_string();
    let court = w.a1.to_string();
    let by_binh = edit_venue(&w, Some(w.binh), &venue, json!({ "opensAt": 420 })).await?;
    assert_eq!(by_binh.status, StatusCode::NOT_FOUND);
    let court_by_binh =
        edit_court(&w, Some(w.binh), &court, json!({ "pricePeak": 150_000 })).await?;
    assert_eq!(court_by_binh.status, StatusCode::NOT_FOUND);
    let by_dung = edit_court(&w, Some(w.dung), &court, json!({ "pricePeak": 150_000 })).await?;
    assert_eq!(by_dung.status, StatusCode::OK);
    assert_eq!(by_dung.body["pricePeak"], 150_000);
    Ok(())
}

#[tokio::test]
async fn ac_12_user_admin_and_guest_cannot_use_the_owner_routes() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let before = snapshot(&w.h).await?;
    let venue = w.venue_a.to_string();
    let court = w.a1.to_string();
    for (who, status) in [
        (Some(w.an), StatusCode::FORBIDDEN),
        (Some(w.admin), StatusCode::FORBIDDEN),
        (None, StatusCode::UNAUTHORIZED),
    ] {
        let by_venue = edit_venue(&w, who, &venue, json!({ "opensAt": 420 })).await?;
        assert_eq!(by_venue.status, status);
        let by_court = edit_court(&w, who, &court, json!({ "pricePeak": 150_000 })).await?;
        assert_eq!(by_court.status, status);
    }
    assert_eq!(snapshot(&w.h).await?, before);
    Ok(())
}

#[tokio::test]
async fn ac_16_owner_lists_only_own_venues_and_staff_lists_the_venue_of_staff() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let staff =
        w.h.user("Nhân viên", "0988888801", "STAFF", Some(w.venue_b))
            .await?;
    let mine =
        w.h.call("GET", "/api/owner/venues", Some(w.binh), None)
            .await?;
    assert_eq!(mine.status, StatusCode::OK);
    assert_eq!(mine.body.as_array().map(Vec::len), Some(1));
    assert_eq!(mine.body[0]["name"], "Cầu lông A");
    assert!(mine.body[0].get("ownerId").is_none());
    let staffs =
        w.h.call("GET", "/api/owner/venues", Some(staff), None)
            .await?;
    assert_eq!(staffs.status, StatusCode::OK);
    assert_eq!(staffs.body[0]["name"], "Cầu lông B");
    for (who, status) in [
        (Some(w.an), StatusCode::FORBIDDEN),
        (Some(w.admin), StatusCode::FORBIDDEN),
        (None, StatusCode::UNAUTHORIZED),
    ] {
        let res = w.h.call("GET", "/api/owner/venues", who, None).await?;
        assert_eq!(res.status, status);
    }
    Ok(())
}

#[tokio::test]
async fn ac_5_parallel_owner_edits_of_different_fields_are_all_kept() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let cookie = session_cookie(w.binh, w.h.clock.now())?;
    let path = format!("/api/owner/venues/{}", w.venue_a);
    let mut tasks = JoinSet::new();
    for body in [json!({ "opensAt": 420 }), json!({ "closesAt": 1320 })] {
        tasks.spawn(send_owned(
            w.h.app.clone(),
            "PATCH",
            path.clone(),
            Some(cookie.clone()),
            Some(body),
        ));
    }
    while let Some(joined) = tasks.join_next().await {
        assert_eq!(joined??.status, StatusCode::OK);
    }
    let row: (i32, i32) =
        sqlx::query_as(r#"SELECT "opensAt", "closesAt" FROM "Venue" WHERE id = $1::text::uuid"#)
            .bind(w.venue_a.to_string())
            .fetch_one(&w.h.pool)
            .await?;
    assert_eq!(row, (420, 1320));
    Ok(())
}
