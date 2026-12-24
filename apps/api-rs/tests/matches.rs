mod booking_world;
mod common;
mod match_world;

use axum::http::StatusCode;
use booking_world::world;
use common::{DB_LOCK, MISSING, TestResult, message, send_owned, session_cookie};
use monsport_api::modules::database::Clock;
use serde_json::json;

#[tokio::test]
async fn ac_1_a_host_opens_one_match_per_booking() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let booking = w.asked(w.an, "20:00", "21:00").await?;
    let body = json!({ "bookingId": booking, "capacity": 4, "pricePerSlot": 50_000 });
    let other = w.post("/api/matches", w.chi, body.clone()).await?;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    let reply = w.post("/api/matches", w.an, body.clone()).await?;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.body["status"], "OPEN");
    assert_eq!(reply.body["joinedCount"], 1);
    assert_eq!(reply.body["joinMode"], "INSTANT");
    assert_eq!(reply.body["hostName"], "An");
    assert_eq!(reply.body["hostSkillLevel"], json!(null));
    assert_eq!(reply.body["startAt"], "2026-11-20T13:00:00.000Z");
    let again = w.post("/api/matches", w.an, body).await?;
    assert_eq!(again.status, StatusCode::CONFLICT);
    assert_eq!(message(&again), "Booking này đã có trận");
    Ok(())
}

#[tokio::test]
async fn ac_2_parallel_opens_give_one_match() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let booking = w.asked(w.an, "20:00", "21:00").await?;
    let cookie = session_cookie(w.an, w.h.clock.now())?;
    let body = json!({ "bookingId": booking, "capacity": 4, "pricePerSlot": 0 });
    let calls: Vec<_> = (0..10)
        .map(|_| {
            tokio::spawn(send_owned(
                w.h.app.clone(),
                "POST",
                "/api/matches".to_owned(),
                Some(cookie.clone()),
                Some(body.clone()),
            ))
        })
        .collect();
    let mut created = 0;
    for call in calls {
        let reply = call.await??;
        if reply.status == StatusCode::CREATED {
            created += 1;
        } else {
            assert_eq!(reply.status, StatusCode::CONFLICT);
        }
    }
    assert_eq!(created, 1);
    Ok(())
}

#[tokio::test]
async fn ac_3_bad_input_answers_the_nestjs_texts() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let cases = [
        (
            json!({ "bookingId": MISSING, "capacity": 1, "pricePerSlot": 0 }),
            "Số suất từ 2 đến 30",
        ),
        (
            json!({ "bookingId": MISSING, "capacity": 4, "pricePerSlot": -1 }),
            "Giá mỗi suất không hợp lệ",
        ),
        (
            json!({ "bookingId": "abc", "capacity": 1, "pricePerSlot": 0 }),
            "Dữ liệu không hợp lệ",
        ),
        (
            json!({ "bookingId": MISSING, "capacity": 4, "pricePerSlot": 0, "sport": "FOOTBALL" }),
            "Dữ liệu không hợp lệ",
        ),
    ];
    for (body, expected) in cases {
        let reply = w.post("/api/matches", w.an, body).await?;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&reply), expected);
    }
    for query in [
        "sport=TENNIS",
        "date=2026-13-45",
        "level=EXPERT",
        "extra=1",
        "sport=FOOTBALL&sport=FOOTBALL",
    ] {
        let path = format!("/api/matches?{query}");
        let reply = w.h.call("GET", &path, None, None).await?;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{query}");
    }
    Ok(())
}

#[tokio::test]
async fn ac_4_the_lobby_filters_and_orders_open_matches_without_a_session() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let late = w.open_match(w.an, "20:00", "21:00", 4, "INSTANT").await?;
    let early = w.open_match(w.chi, "18:00", "19:00", 4, "INSTANT").await?;
    let all = w.h.call("GET", "/api/matches", None, None).await?;
    assert_eq!(all.status, StatusCode::OK);
    assert_eq!(all.body[0]["id"], early.as_str());
    assert_eq!(all.body[1]["id"], late.as_str());
    for (query, count) in [
        ("sport=BADMINTON", 2),
        ("sport=FOOTBALL", 0),
        ("level=BEGINNER", 0),
        ("date=2026-11-20", 2),
        ("date=2026-11-19", 0),
        ("date=2026-11-21", 0),
    ] {
        let path = format!("/api/matches?{query}");
        let reply = w.h.call("GET", &path, None, None).await?;
        assert_eq!(reply.body.as_array().map(Vec::len), Some(count), "{query}");
    }
    let booking = w.booking_of(&late).await?;
    w.act(w.binh, &booking, "confirm").await?;
    w.set_time("18:00")?;
    let started = w.h.call("GET", "/api/matches", None, None).await?;
    assert_eq!(started.body.as_array().map(Vec::len), Some(1));
    Ok(())
}

#[tokio::test]
async fn ac_5_the_host_cancels_the_match_and_the_booking() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.open_match(w.an, "20:00", "21:00", 4, "INSTANT").await?;
    w.move_in(w.chi, &id, "join").await?;
    let other = w.move_in(w.chi, &id, "cancel").await?;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    let reply = w.move_in(w.an, &id, "cancel").await?;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["status"], "CANCELLED");
    assert_eq!(reply.body["bookingStatus"], "CANCELLED");
    assert_eq!(w.status(&w.booking_of(&id).await?).await?, "CANCELLED");
    assert_eq!(w.notifications(w.chi).await?, ["MATCH_CANCELLED"]);
    let again = w.move_in(w.an, &id, "cancel").await?;
    assert_eq!(message(&again), "Trận này không hủy được nữa");
    Ok(())
}

#[tokio::test]
async fn ac_6_a_late_cancel_of_a_confirmed_booking_tells_the_host_to_call() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.open_match(w.an, "20:00", "21:00", 4, "INSTANT").await?;
    let booking = w.booking_of(&id).await?;
    w.act(w.binh, &booking, "confirm").await?;
    w.set_time("14:01")?;
    let reply = w.move_in(w.an, &id, "cancel").await?;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(
        message(&reply),
        "Còn dưới 6 giờ nữa tới giờ bắt đầu. Hãy gọi chủ sân"
    );
    Ok(())
}

#[tokio::test]
async fn ac_7_joined_lists_my_matches_and_finishes_past_ones() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.open_match(w.an, "20:00", "21:00", 4, "INSTANT").await?;
    let booking = w.booking_of(&id).await?;
    w.act(w.binh, &booking, "confirm").await?;
    w.set_time("21:00")?;
    let mine = w.get("/api/matches/joined", w.an).await?;
    assert_eq!(mine.body[0]["status"], "FINISHED");
    assert_eq!(w.get("/api/matches/joined", w.chi).await?.body, json!([]));
    let anonymous = w.h.call("GET", "/api/matches/joined", None, None).await?;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
    Ok(())
}
