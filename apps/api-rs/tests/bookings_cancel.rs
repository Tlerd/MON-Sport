mod booking_world;
mod common;

use axum::http::StatusCode;
use booking_world::{World, world};
use common::{DB_LOCK, MISSING, TestResult, message};
use serde_json::json;

const BUSY: &str = "Yêu cầu đang được xử lý, hãy thử lại";
const GONE: &str = "Booking này không hủy được nữa";

async fn cancel(w: &World, who: uuid::Uuid, id: &str) -> TestResult<common::Reply> {
    let path = format!("/api/bookings/{id}/cancel");
    w.h.call("POST", &path, Some(who), None).await
}

#[tokio::test]
async fn ac_5_a_user_cancel_cancels_the_match_and_tells_the_players() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "20:00", "21:00").await?;
    let game = w.add_match(&id, w.chi).await?;
    assert_eq!(cancel(&w, w.chi, &id).await?.status, StatusCode::NOT_FOUND);
    assert_eq!(
        cancel(&w, w.an, MISSING).await?.status,
        StatusCode::NOT_FOUND
    );
    let reply = cancel(&w, w.an, &id).await?;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["status"], "CANCELLED");
    assert_eq!(reply.body["cancelledAt"], "2026-11-20T03:00:00.000Z");
    assert_eq!(reply.body["match"]["status"], "CANCELLED");
    assert_eq!(w.match_status(game).await?, "CANCELLED");
    assert_eq!(w.notifications(w.chi).await?, ["MATCH_CANCELLED"]);
    assert_eq!(message(&cancel(&w, w.an, &id).await?), GONE);
    Ok(())
}

#[tokio::test]
async fn ac_7_a_late_user_cancel_says_call_the_owner() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "20:00", "21:00").await?;
    w.act(w.binh, &id, "confirm").await?;
    w.set_time("14:30")?;
    let late = cancel(&w, w.an, &id).await?;
    assert_eq!(
        message(&late),
        "Còn dưới 6 giờ nữa tới giờ bắt đầu. Hãy gọi chủ sân"
    );
    w.set_time("14:00")?;
    assert_eq!(cancel(&w, w.an, &id).await?.status, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn ac_8_the_owner_cancels_a_confirmed_booking_only() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "20:00", "21:00").await?;
    let pending = w.act(w.binh, &id, "cancel").await?;
    assert_eq!(
        message(&pending),
        "Yêu cầu đang chờ xác nhận. Hãy từ chối yêu cầu này"
    );
    w.act(w.binh, &id, "confirm").await?;
    assert_eq!(
        w.act(w.dung, &id, "cancel").await?.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        w.act(w.staff, &id, "cancel").await?.status,
        StatusCode::FORBIDDEN
    );
    let done = w.act(w.binh, &id, "cancel").await?;
    assert_eq!(done.body["status"], "CANCELLED");
    assert_eq!(message(&w.act(w.binh, &id, "cancel").await?), GONE);
    let bad = w.act(w.binh, "x", "cancel").await?;
    assert_eq!(message(&bad), "Dữ liệu không hợp lệ");
    Ok(())
}

async fn run(w: &World, sql: &str) -> TestResult {
    sqlx::raw_sql(sql).execute(&w.h.pool).await?;
    Ok(())
}

const DISARM: &str = r#"DROP TRIGGER IF EXISTS "rs_fault" ON "Booking"; DROP FUNCTION IF EXISTS rs_fault(); DROP SEQUENCE IF EXISTS rs_fault_seq"#;

async fn arm(w: &World, event: &str, first: &str, rest: Option<&str>) -> TestResult {
    let then = rest.map_or_else(String::new, |code| {
        format!("RAISE EXCEPTION USING ERRCODE = '{code}';")
    });
    run(w, DISARM).await?;
    run(
        w,
        &format!(
            r#"CREATE SEQUENCE rs_fault_seq;
            CREATE FUNCTION rs_fault() RETURNS trigger LANGUAGE plpgsql AS $$
            BEGIN
              IF nextval('rs_fault_seq') = 1 THEN RAISE EXCEPTION USING ERRCODE = '{first}'; END IF;
              {then}
              RETURN NULL;
            END $$;
            CREATE TRIGGER "rs_fault" BEFORE {event} ON "Booking" FOR EACH STATEMENT EXECUTE FUNCTION rs_fault()"#
        ),
    )
    .await
}

async fn attempts(w: &World) -> TestResult<i64> {
    let count = w.h.count("SELECT last_value FROM rs_fault_seq").await?;
    run(w, DISARM).await?;
    Ok(count)
}

#[tokio::test]
async fn ac_14_a_deadlock_retries_inserts_and_lists_and_answers_409_elsewhere() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "20:00", "21:00").await?;

    arm(&w, "INSERT", "40P01", None).await?;
    let retried = w.ask(w.an, "18:00", "19:00").await;
    let count = attempts(&w).await?;
    assert_eq!(retried?.status, StatusCode::CREATED);
    assert_eq!(count, 2);

    arm(&w, "INSERT", "40P01", Some("23P01")).await?;
    let taken = w.enter(w.binh, "16:00", "17:00").await;
    attempts(&w).await?;
    assert_eq!(message(&taken?), "Khung giờ này vừa có người đặt");

    arm(&w, "INSERT", "40P01", Some("40P01")).await?;
    let busy = w.enter(w.binh, "16:00", "17:00").await;
    let count = attempts(&w).await?;
    let busy = busy?;
    assert_eq!(
        busy.body,
        json!({ "message": BUSY, "error": "Conflict", "statusCode": 409 })
    );
    assert_eq!(count, 2);

    arm(&w, "UPDATE", "40P01", None).await?;
    let listed = w.get("/api/bookings/mine", w.an).await;
    let count = attempts(&w).await?;
    assert_eq!(listed?.status, StatusCode::OK);
    assert!(count >= 2);

    arm(&w, "UPDATE", "40P01", Some("40P01")).await?;
    let mine = w.get("/api/bookings/mine", w.an).await;
    let owner = w.get("/api/owner/bookings", w.binh).await;
    attempts(&w).await?;
    assert_eq!(message(&mine?), BUSY);
    assert_eq!(message(&owner?), BUSY);

    for (who, path) in [
        (w.an, format!("/api/bookings/{id}/cancel")),
        (w.binh, format!("/api/owner/bookings/{id}/confirm")),
        (w.binh, format!("/api/owner/bookings/{id}/cancel")),
    ] {
        arm(&w, "UPDATE", "40P01", None).await?;
        let reply = w.h.call("POST", &path, Some(who), None).await;
        let count = attempts(&w).await?;
        assert_eq!(message(&reply?), BUSY);
        assert_eq!(count, 1);
    }
    Ok(())
}

#[tokio::test]
async fn ac_13_a_cancel_against_many_writers_gives_no_500_and_no_double_booking() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.asked(w.an, "20:00", "21:00").await?;
    w.act(w.binh, &id, "confirm").await?;
    let calls: Vec<_> = (0..20)
        .map(|n| {
            let (who, path) = if n % 2 == 0 {
                (w.chi, "/api/bookings")
            } else {
                (w.binh, "/api/owner/bookings")
            };
            let body = w.slot(w.a1, "20:00", "21:00");
            let cookie = common::session_cookie(who, common::at("2026-11-20T10:00:00+07:00")?)?;
            Ok(tokio::spawn(common::send_owned(
                w.h.app.clone(),
                "POST",
                path.to_owned(),
                Some(cookie),
                Some(body),
            )))
        })
        .collect::<TestResult<_>>()?;
    assert_eq!(cancel(&w, w.an, &id).await?.status, StatusCode::OK);
    for call in calls {
        let reply = call.await??;
        assert!(reply.status == StatusCode::CREATED || reply.status == StatusCode::CONFLICT);
    }
    let live =
        w.h.count(r#"SELECT count(*) FROM "Booking" WHERE status IN ('PENDING', 'CONFIRMED')"#)
            .await?;
    assert!(live <= 1);
    Ok(())
}
