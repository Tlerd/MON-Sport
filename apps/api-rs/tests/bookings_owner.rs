mod booking_world;
mod common;

use axum::http::StatusCode;
use booking_world::{vn, world};
use common::{DB_LOCK, MISSING, TestResult, message};
use serde_json::json;

const TAKEN: &str = "Khung giờ này vừa có người đặt";
const RECURRING: &str = "/api/owner/bookings/recurring";

#[tokio::test]
async fn ac_1_a_phone_booking_is_confirmed_at_once() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let mut body = w.slot(w.a1, "17:00", "18:00");
    body["customerName"] = json!("  Chú Tư ");
    body["customerPhone"] = json!("0987654321");
    let reply = w.post("/api/owner/bookings", w.staff, body).await?;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.body["status"], "CONFIRMED");
    assert_eq!(reply.body["source"], "PHONE");
    assert_eq!(reply.body["priceTotal"], 120_000);
    assert_eq!(reply.body["confirmDeadline"], json!(null));
    assert_eq!(
        reply.body["customer"],
        json!({ "name": "Chú Tư", "phone": "0987654321" })
    );
    let taken = w.enter(w.binh, "17:30", "18:30").await?;
    assert_eq!(message(&taken), TAKEN);
    assert!(w.notifications(w.binh).await?.is_empty());
    let next = w.enter(w.binh, "18:00", "19:00").await?;
    assert_eq!(next.body["customer"], json!({ "name": "", "phone": null }));
    Ok(())
}

#[tokio::test]
async fn ac_3_a_phone_booking_keeps_scope_and_time_rules() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let other = w.enter(w.dung, "17:00", "18:00").await?;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    assert_eq!(message(&other), "Không tìm thấy sân");
    assert_eq!(
        w.enter(w.an, "17:00", "18:00").await?.status,
        StatusCode::FORBIDDEN
    );
    let past = w.enter(w.binh, "10:00", "11:00").await?;
    assert_eq!(message(&past), "Giờ bắt đầu đã qua");
    let mut body = w.slot(w.a1, "17:00", "18:00");
    body["customerPhone"] = json!("12");
    let phone = w.post("/api/owner/bookings", w.binh, body).await?;
    assert_eq!(
        message(&phone),
        "Số điện thoại có 10 chữ số và bắt đầu bằng 0"
    );
    let missing = json!({ "courtId": MISSING, "startAt": vn("17:00"), "endAt": vn("18:00") });
    let reply = w.post("/api/owner/bookings", w.binh, missing).await?;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn ac_2_a_series_skips_taken_weeks_and_shares_an_id() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let second = json!({ "courtId": w.a1, "startAt": "2026-11-27T17:00:00+07:00", "endAt": "2026-11-27T18:00:00+07:00" });
    w.post("/api/owner/bookings", w.binh, second).await?;
    let mut body = w.slot(w.a1, "17:00", "18:00");
    body["weeks"] = json!(3);
    let reply = w.post(RECURRING, w.staff, body.clone()).await?;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(
        reply.body["skipped"],
        json!([{ "startAt": "2026-11-27T10:00:00.000Z", "endAt": "2026-11-27T11:00:00.000Z" }])
    );
    assert_eq!(reply.body["created"].as_array().map(Vec::len), Some(2));
    assert_eq!(reply.body["created"][0]["seriesId"], reply.body["seriesId"]);
    assert_eq!(
        reply.body["created"][1]["startAt"],
        "2026-12-04T10:00:00.000Z"
    );
    let all = w.post(RECURRING, w.binh, body.clone()).await?;
    assert_eq!(all.status, StatusCode::CONFLICT);
    assert_eq!(message(&all), "Mọi buổi đều đã có người đặt");
    assert_eq!(
        w.post(RECURRING, w.dung, body).await?.status,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[tokio::test]
async fn ac_4_the_owner_marks_a_confirmed_booking_paid() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "20:00", "21:00").await?;
    let path = format!("/api/owner/bookings/{id}/paid");
    let paid = json!({ "paidAtVenue": true });
    let early =
        w.h.call("PATCH", &path, Some(w.binh), Some(paid.clone()))
            .await?;
    assert_eq!(
        message(&early),
        "Chỉ đánh dấu thu tiền cho booking đã xác nhận"
    );
    w.act(w.binh, &id, "confirm").await?;
    for who in [w.dung, w.binh] {
        let reply =
            w.h.call("PATCH", &path, Some(who), Some(paid.clone()))
                .await?;
        if who == w.binh {
            assert_eq!(reply.body, json!({ "id": id, "paidAtVenue": true }));
        } else {
            assert_eq!(reply.status, StatusCode::NOT_FOUND);
        }
    }
    let staff = w.h.call("PATCH", &path, Some(w.staff), Some(paid)).await?;
    assert_eq!(staff.status, StatusCode::FORBIDDEN);
    let bad =
        w.h.call("PATCH", &path, Some(w.binh), Some(json!({})))
            .await?;
    assert_eq!(message(&bad), "Dữ liệu thu tiền không hợp lệ");
    Ok(())
}
