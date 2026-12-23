mod booking_world;
mod common;

use axum::http::StatusCode;
use booking_world::world;
use common::{DB_LOCK, TestResult, message, send_owned, session_cookie, wait_blocked_by};
use monsport_api::modules::database::Clock;
use serde_json::json;

const TAKEN: &str = "Khung giờ này vừa có người đặt";

#[tokio::test]
async fn ac_1_parallel_requests_for_one_slot_give_one_booking() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let cookie = session_cookie(w.an, w.h.clock.now())?;
    let calls: Vec<_> = (0..20)
        .map(|_| {
            tokio::spawn(send_owned(
                w.h.app.clone(),
                "POST",
                "/api/bookings".to_owned(),
                Some(cookie.clone()),
                Some(w.slot(w.a1, "20:00", "21:00")),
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
            assert_eq!(
                reply.body,
                json!({ "message": TAKEN, "error": "Conflict", "statusCode": 409 })
            );
        }
    }
    assert_eq!(created, 1);
    assert_eq!(w.notifications(w.binh).await?, ["BOOKING_REQUESTED"]);
    Ok(())
}

#[tokio::test]
async fn ac_2_a_request_answers_the_booking_view_with_the_peak_price() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let reply = w.ask(w.an, "20:00", "21:00").await?;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.body["status"], "PENDING");
    assert_eq!(reply.body["source"], "APP");
    assert_eq!(reply.body["priceTotal"], 120_000);
    assert_eq!(reply.body["seriesId"], json!(null));
    assert_eq!(reply.body["startAt"], "2026-11-20T13:00:00.000Z");
    assert_eq!(reply.body["confirmDeadline"], "2026-11-20T05:00:00.000Z");
    assert_eq!(
        w.ask(w.chi, "21:00", "22:00").await?.status,
        StatusCode::CREATED
    );
    Ok(())
}

#[tokio::test]
async fn ac_6_a_request_off_the_rules_is_refused() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    for (start, end, text) in [
        ("19:15", "20:15", "Giờ phải theo bước 30 phút"),
        ("19:00", "19:30", "Mỗi booking dài ít nhất 1 giờ"),
        ("05:00", "06:00", "Ngoài giờ mở cửa"),
        ("22:30", "23:30", "Ngoài giờ mở cửa"),
    ] {
        let reply = w.ask(w.an, start, end).await?;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&reply), text);
    }
    w.set_time("19:10")?;
    let late = w.ask(w.an, "20:00", "21:00").await?;
    assert_eq!(message(&late), "Đã quá hạn đặt trong app. Hãy gọi chủ sân");
    w.set_time("19:00")?;
    assert_eq!(
        w.ask(w.an, "20:00", "21:00").await?.status,
        StatusCode::CREATED
    );
    assert_eq!(
        w.ask(w.binh, "21:00", "22:00").await?.status,
        StatusCode::FORBIDDEN
    );
    Ok(())
}

#[tokio::test]
async fn ac_14_an_expired_request_frees_its_slot_and_cancels_its_match() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let first = w.asked(w.an, "20:00", "21:00").await?;
    let game = w.add_match(&first, w.chi).await?;
    w.set_time("12:01")?;
    assert_eq!(
        w.ask(w.chi, "20:00", "21:00").await?.status,
        StatusCode::CREATED
    );
    assert_eq!(w.status(&first).await?, "EXPIRED");
    assert_eq!(w.match_status(game).await?, "CANCELLED");
    Ok(())
}

#[tokio::test]
async fn ac_12_the_owner_confirms_and_rejects_with_notifications() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let first = w.asked(w.an, "19:00", "20:00").await?;
    let second = w.asked(w.an, "20:00", "21:00").await?;
    let game = w.add_match(&second, w.chi).await?;
    assert_eq!(
        w.act(w.dung, &first, "confirm").await?.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.act(w.admin, &first, "confirm").await?.status,
        StatusCode::FORBIDDEN
    );
    let confirmed = w.act(w.staff, &first, "confirm").await?;
    assert_eq!(confirmed.status, StatusCode::OK);
    assert_eq!(confirmed.body["status"], "CONFIRMED");
    assert_eq!(confirmed.body["confirmedAt"], "2026-11-20T03:00:00.000Z");
    let rejected = w.act(w.binh, &second, "reject").await?;
    assert_eq!(rejected.body["status"], "REJECTED");
    assert_eq!(w.match_status(game).await?, "CANCELLED");
    assert_eq!(
        w.notifications(w.an).await?,
        ["BOOKING_CONFIRMED", "BOOKING_REJECTED"]
    );
    assert_eq!(w.notifications(w.chi).await?, ["MATCH_CANCELLED"]);
    let again = w.act(w.binh, &first, "reject").await?;
    assert_eq!(message(&again), "Yêu cầu không còn chờ xác nhận");
    let bad = w.act(w.binh, "nope", "confirm").await?;
    assert_eq!(message(&bad), "Validation failed (uuid is expected)");
    let recurring = w.act(w.binh, "recurring", "confirm").await?;
    assert_eq!(recurring.status, StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn ac_15_a_confirm_after_the_deadline_gives_409_and_keeps_the_expire() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "20:00", "21:00").await?;
    w.set_time("12:01")?;
    let reply = w.act(w.binh, &id, "confirm").await?;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(message(&reply), "Yêu cầu đã hết hạn");
    assert_eq!(w.status(&id).await?, "EXPIRED");
    Ok(())
}

#[tokio::test]
async fn ac_16_each_write_takes_the_court_lock_before_it_runs() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "20:00", "21:00").await?;
    for (who, path) in [
        (w.binh, format!("/api/owner/bookings/{id}/confirm")),
        (w.an, format!("/api/bookings/{id}/cancel")),
    ] {
        let mut holder = w.h.pool.begin().await?;
        let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
            .fetch_one(&mut *holder)
            .await?;
        sqlx::query(r#"SELECT 1 FROM "Court" WHERE id = $1::text::uuid FOR UPDATE"#)
            .bind(w.a1.to_string())
            .execute(&mut *holder)
            .await?;
        let cookie = session_cookie(who, w.h.clock.now())?;
        let call = tokio::spawn(send_owned(
            w.h.app.clone(),
            "POST",
            path,
            Some(cookie),
            None,
        ));
        assert!(wait_blocked_by(&w.h.pool, pid).await?);
        assert!(!call.is_finished());
        holder.commit().await?;
        let reply = call.await??;
        assert_ne!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    }
    Ok(())
}

#[tokio::test]
async fn ac_18_the_owner_list_shows_the_customer_and_keeps_scope() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    w.asked(w.an, "20:00", "21:00").await?;
    for who in [w.binh, w.staff] {
        let reply = w.get("/api/owner/bookings", who).await?;
        assert_eq!(
            reply.body[0]["customer"],
            json!({ "name": "An", "phone": "0901234567" })
        );
        assert_eq!(reply.body[0]["paidAtVenue"], false);
    }
    assert_eq!(w.get("/api/owner/bookings", w.dung).await?.body, json!([]));
    assert_eq!(
        w.get("/api/owner/bookings", w.an).await?.status,
        StatusCode::FORBIDDEN
    );
    for path in [
        "/api/owner/bookings?status=",
        "/api/owner/bookings?status=pending",
        "/api/owner/bookings?status=PENDING&status=PENDING",
    ] {
        assert_eq!(
            message(&w.get(path, w.binh).await?),
            "Trạng thái không hợp lệ"
        );
    }
    let confirmed = w
        .get("/api/owner/bookings?status=CONFIRMED", w.binh)
        .await?;
    assert_eq!(confirmed.body, json!([]));
    w.set_time("12:01")?;
    let expired = w.get("/api/owner/bookings?status=EXPIRED", w.staff).await?;
    assert_eq!(expired.body.as_array().map(Vec::len), Some(1));
    Ok(())
}

#[tokio::test]
async fn ac_19_mine_lists_only_own_bookings_and_finishes_past_matches() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "13:00", "14:00").await?;
    w.act(w.binh, &id, "confirm").await?;
    let game = w.add_match(&id, w.chi).await?;
    w.set_time("14:00")?;
    let reply = w.get("/api/bookings/mine", w.an).await?;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body[0]["courtName"], "Sân 1");
    assert_eq!(reply.body[0]["venueName"], "Cầu lông A");
    assert_eq!(reply.body[0]["venuePhone"], "0911111111");
    assert_eq!(reply.body[0]["match"]["status"], "FINISHED");
    assert_eq!(w.match_status(game).await?, "FINISHED");
    assert_eq!(w.get("/api/bookings/mine", w.chi).await?.body, json!([]));
    Ok(())
}
