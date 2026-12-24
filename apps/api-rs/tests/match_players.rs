mod booking_world;
mod common;
mod match_world;

use axum::http::StatusCode;
use booking_world::world;
use common::{
    DB_LOCK, MISSING, TestResult, db_url, message, ms_of, send_owned, session_cookie,
    wait_blocked_by,
};
use monsport_api::modules::database::Clock;
use monsport_api::shared::messages::MSG_FORBIDDEN;
use serde_json::{Value, json};
use sqlx::{Connection, PgConnection};

#[tokio::test]
async fn ac_8_only_the_host_reads_player_phones() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.open_match(w.an, "20:00", "21:00", 4, "INSTANT").await?;
    let joined = w.move_in(w.chi, &id, "join").await?;
    assert_eq!(joined.status, StatusCode::OK);
    assert_eq!(joined.body["viewerRole"], "PLAYER");
    assert!(joined.body.get("pendingCount").is_none());
    assert!(!joined.body.to_string().contains("09012345"));
    let path = format!("/api/matches/{id}");
    let outsider = w.h.user("Lan", "0901234570", "USER", None).await?;
    let seen = w.get(&path, outsider).await?;
    assert_eq!(seen.body["viewerRole"], "NONE");
    assert_eq!(seen.body["myRequest"], Value::Null);
    assert_eq!(seen.body["players"][0]["phone"], Value::Null);
    assert_eq!(seen.body["players"][1]["phone"], Value::Null);
    let host = w.get(&path, w.an).await?;
    assert_eq!(host.body["viewerRole"], "HOST");
    assert_eq!(host.body["pendingCount"], 0);
    assert_eq!(host.body["players"][1]["phone"], "0901234568");
    for suffix in ["requests", "ratings"] {
        let denied = w.get(&format!("{path}/{suffix}"), w.chi).await?;
        assert_eq!(denied.status, StatusCode::FORBIDDEN);
        assert!(!denied.body.to_string().contains("09012345"));
    }
    for who in [w.binh, w.staff, w.admin] {
        assert_eq!(w.get(&path, who).await?.status, StatusCode::FORBIDDEN);
    }
    let missing = w.get(&format!("/api/matches/{MISSING}"), w.an).await?;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let bad = w.get("/api/matches/abc", w.an).await?;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn ac_9_parallel_joins_never_pass_the_capacity() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.open_match(w.an, "20:00", "21:00", 3, "INSTANT").await?;
    let mut calls = Vec::new();
    for i in 0..8 {
        let phone = format!("070000000{i}");
        let user = w.h.user(&format!("P{i}"), &phone, "USER", None).await?;
        calls.push(tokio::spawn(send_owned(
            w.h.app.clone(),
            "POST",
            format!("/api/matches/{id}/join"),
            Some(session_cookie(user, w.h.clock.now())?),
            None,
        )));
    }
    let mut joined = 0;
    for call in calls {
        let reply = call.await??;
        if reply.status == StatusCode::OK {
            joined += 1;
        } else {
            let texts = ["Trận đã đủ người", "Trận này không vào được nữa"];
            assert!(texts.contains(&message(&reply)));
        }
    }
    assert_eq!(joined, 2);
    let sql = r#"SELECT count(*) FROM "MatchPlayer" WHERE status = 'ACTIVE'"#;
    assert_eq!(w.h.count(sql).await?, 3);
    let seen = w.get(&format!("/api/matches/{id}"), w.an).await?;
    assert_eq!(seen.body["status"], "FULL");
    Ok(())
}

#[tokio::test]
async fn ac_10_leave_frees_the_slot_and_the_host_cannot_leave() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.open_match(w.an, "20:00", "21:00", 2, "INSTANT").await?;
    let outside = w.move_in(w.chi, &id, "leave").await?;
    assert_eq!(message(&outside), "Bạn không ở trong trận này");
    w.move_in(w.chi, &id, "join").await?;
    let twice = w.move_in(w.chi, &id, "join").await?;
    assert_eq!(message(&twice), "Bạn đã ở trong trận này");
    let host = w.move_in(w.an, &id, "leave").await?;
    assert_eq!(message(&host), "Host không rời trận được. Hãy hủy trận");
    let left = w.move_in(w.chi, &id, "leave").await?;
    assert_eq!(left.status, StatusCode::OK);
    assert_eq!(left.body["status"], "OPEN");
    assert_eq!(left.body["joinedCount"], 1);
    assert_eq!(left.body["viewerRole"], "NONE");
    Ok(())
}

#[tokio::test]
async fn ac_11_the_host_decides_join_requests() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.open_match(w.an, "20:00", "21:00", 2, "APPROVAL").await?;
    let lan = w.h.user("Lan", "0901234570", "USER", None).await?;
    let asked = w.move_in(w.chi, &id, "join").await?;
    assert_eq!(asked.body["myRequest"], "PENDING");
    w.move_in(lan, &id, "join").await?;
    let queue = w.get(&format!("/api/matches/{id}/requests"), w.an).await?;
    assert_eq!(queue.body[0]["phone"], "0901234568");
    assert_eq!(
        queue.body[0]["reputation"],
        json!({ "ratingAvg": null, "ratingCount": 0, "noShowCount": 0 })
    );
    assert_eq!(queue.body.as_array().map(Vec::len), Some(2));
    let approve = format!("requests/{}/approve", w.chi);
    let by_other = w.move_in(lan, &id, &approve).await?;
    assert_eq!(by_other.status, StatusCode::FORBIDDEN);
    let approved = w.move_in(w.an, &id, &approve).await?;
    assert_eq!(approved.body["status"], "FULL");
    assert_eq!(approved.body["pendingCount"], 1);
    let again = w.move_in(w.an, &id, &approve).await?;
    assert_eq!(message(&again), "Yêu cầu này không còn chờ duyệt");
    let second = format!("requests/{lan}/approve");
    let full = w.move_in(w.an, &id, &second).await?;
    assert_eq!(message(&full), "Trận đã đủ người");
    let second = format!("requests/{lan}/reject");
    let rejected = w.move_in(w.an, &id, &second).await?;
    assert_eq!(rejected.status, StatusCode::OK);
    let blocked = w.move_in(lan, &id, "join").await?;
    assert_eq!(message(&blocked), "Host đã từ chối yêu cầu của bạn");
    let unknown = format!("requests/{MISSING}/approve");
    let missing = w.move_in(w.an, &id, &unknown).await?;
    assert_eq!(message(&missing), "Không tìm thấy yêu cầu");
    assert_eq!(w.notifications(w.chi).await?, ["MATCH_JOIN_APPROVED"]);
    assert_eq!(w.notifications(lan).await?, ["MATCH_JOIN_REJECTED"]);
    Ok(())
}

#[tokio::test]
async fn ac_12_the_host_rates_players_inside_the_window() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;
    let id = w.open_match(w.an, "20:00", "21:00", 4, "INSTANT").await?;
    w.move_in(w.chi, &id, "join").await?;
    let booking = w.booking_of(&id).await?;
    w.act(w.binh, &booking, "confirm").await?;
    let path = format!("/api/matches/{id}/ratings/{}", w.chi);
    let rate = |body: Value| w.h.call("PUT", &path, Some(w.an), Some(body));
    let early = rate(json!({ "stars": 4, "noShow": false })).await?;
    assert_eq!(message(&early), "Trận chưa bắt đầu, chưa chấm điểm được");
    w.set_time("20:00")?;
    let both = rate(json!({ "stars": 4, "noShow": true })).await?;
    assert_eq!(message(&both), "Chọn số sao, hoặc chọn Vắng mặt");
    let six = rate(json!({ "stars": 6, "noShow": false })).await?;
    assert_eq!(message(&six), "Dữ liệu không hợp lệ");
    let first = rate(json!({ "stars": 4, "noShow": false })).await?;
    assert_eq!(first.status, StatusCode::OK);
    let second = rate(json!({ "stars": null, "noShow": true })).await?;
    assert_eq!(
        second.body,
        json!({ "userId": w.chi, "name": "Chi", "stars": null, "noShow": true })
    );
    let listed = w.get(&format!("/api/matches/{id}/ratings"), w.an).await?;
    assert_eq!(listed.body, json!([second.body]));
    Ok(())
}

#[tokio::test]
async fn ac_12a_rate_checks_host_first_uses_clock_and_locks_in_order() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;

    let pending_match = w.open_match(w.an, "20:00", "21:00", 4, "INSTANT").await?;
    w.move_in(w.chi, &pending_match, "join").await?;
    let pending_booking = w.booking_of(&pending_match).await?;
    sqlx::query(
        r#"UPDATE "Booking" SET "confirmDeadline" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid"#,
    )
    .bind(&pending_booking)
    .bind(ms_of(w.h.clock.now())? - 1000)
    .execute(&w.h.pool)
    .await?;

    let denied =
        w.h.call(
            "PUT",
            &format!("/api/matches/{pending_match}/ratings/{}", w.chi),
            Some(w.chi),
            Some(json!({ "stars": 5, "noShow": false })),
        )
        .await?;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    assert_eq!(message(&denied), MSG_FORBIDDEN);
    assert_eq!(w.status(&pending_booking).await?, "PENDING");

    let live_match = w.open_match(w.an, "22:00", "23:00", 4, "INSTANT").await?;
    w.move_in(w.chi, &live_match, "join").await?;
    let live_booking = w.booking_of(&live_match).await?;
    w.act(w.binh, &live_booking, "confirm").await?;
    w.set_time("22:00")?;

    let path = format!("/api/matches/{live_match}/ratings/{}", w.chi);
    let first =
        w.h.call(
            "PUT",
            &path,
            Some(w.an),
            Some(json!({ "stars": 4, "noShow": false })),
        )
        .await?;
    assert_eq!(first.status, StatusCode::OK);
    let t1_ms = ms_of(w.h.clock.now())?;
    let (created_1, updated_1): (i64, i64) = sqlx::query_as(
        r#"SELECT (EXTRACT(EPOCH FROM "createdAt") * 1000)::bigint,
                  (EXTRACT(EPOCH FROM "updatedAt") * 1000)::bigint
           FROM "PlayerRating"
           WHERE "matchId" = $1::text::uuid AND "playerId" = $2::text::uuid"#,
    )
    .bind(&live_match)
    .bind(w.chi.to_string())
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(created_1, t1_ms);
    assert_eq!(updated_1, t1_ms);

    w.set_time("22:05")?;
    let second =
        w.h.call(
            "PUT",
            &path,
            Some(w.an),
            Some(json!({ "stars": 5, "noShow": false })),
        )
        .await?;
    assert_eq!(second.status, StatusCode::OK);
    let t2_ms = ms_of(w.h.clock.now())?;
    let (created_2, updated_2): (i64, i64) = sqlx::query_as(
        r#"SELECT (EXTRACT(EPOCH FROM "createdAt") * 1000)::bigint,
                  (EXTRACT(EPOCH FROM "updatedAt") * 1000)::bigint
           FROM "PlayerRating"
           WHERE "matchId" = $1::text::uuid AND "playerId" = $2::text::uuid"#,
    )
    .bind(&live_match)
    .bind(w.chi.to_string())
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(created_2, t1_ms);
    assert_eq!(updated_2, t2_ms);

    let mut blocker = PgConnection::connect(&db_url()).await?;
    let mut tx = blocker.begin().await?;
    let blocker_pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *tx)
        .await?;
    sqlx::query(r#"SELECT 1 FROM "Court" WHERE id = $1::text::uuid FOR UPDATE"#)
        .bind(w.a1.to_string())
        .execute(&mut *tx)
        .await?;

    let handle = tokio::spawn(send_owned(
        w.h.app.clone(),
        "PUT",
        path,
        Some(session_cookie(w.an, w.h.clock.now())?),
        Some(json!({ "stars": 3, "noShow": false })),
    ));
    assert!(wait_blocked_by(&w.h.pool, blocker_pid).await?);

    sqlx::query(r#"UPDATE "Match" SET status = 'CANCELLED' WHERE id = $1::text::uuid"#)
        .bind(&live_match)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    let reply = handle.await??;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    let stars_after: i32 = sqlx::query_scalar(
        r#"SELECT stars FROM "PlayerRating" WHERE "matchId" = $1::text::uuid AND "playerId" = $2::text::uuid"#,
    )
    .bind(&live_match)
    .bind(w.chi.to_string())
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(stars_after, 5);
    Ok(())
}

#[tokio::test]
async fn ac_pending_leave_on_cancelled_or_started_match_returns_not_in_match() -> TestResult {
    let _lock = DB_LOCK.lock().await;
    let w = world().await?;

    let cancelled_id = w.open_match(w.an, "20:00", "21:00", 2, "APPROVAL").await?;
    let asked_cancelled = w.move_in(w.chi, &cancelled_id, "join").await?;
    assert_eq!(asked_cancelled.body["myRequest"], "PENDING");
    let cancel_res = w.move_in(w.an, &cancelled_id, "cancel").await?;
    assert_eq!(cancel_res.status, StatusCode::OK);
    let leave_cancelled = w.move_in(w.chi, &cancelled_id, "leave").await?;
    assert_eq!(leave_cancelled.status, StatusCode::CONFLICT);
    assert_eq!(message(&leave_cancelled), "Bạn không ở trong trận này");
    let cancelled_status: String = sqlx::query_scalar(
        r#"SELECT status::text FROM "MatchPlayer" WHERE "matchId" = $1::text::uuid AND "userId" = $2::text::uuid"#,
    )
    .bind(&cancelled_id)
    .bind(w.chi.to_string())
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(cancelled_status, "PENDING");

    let started_id = w.open_match(w.an, "21:00", "22:00", 2, "APPROVAL").await?;
    let booking = w.booking_of(&started_id).await?;
    w.act(w.binh, &booking, "confirm").await?;
    let asked_started = w.move_in(w.chi, &started_id, "join").await?;
    assert_eq!(asked_started.body["myRequest"], "PENDING");
    w.set_time("21:00")?;
    let leave_started = w.move_in(w.chi, &started_id, "leave").await?;
    assert_eq!(leave_started.status, StatusCode::CONFLICT);
    assert_eq!(message(&leave_started), "Bạn không ở trong trận này");
    let started_status: String = sqlx::query_scalar(
        r#"SELECT status::text FROM "MatchPlayer" WHERE "matchId" = $1::text::uuid AND "userId" = $2::text::uuid"#,
    )
    .bind(&started_id)
    .bind(w.chi.to_string())
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(started_status, "PENDING");
    Ok(())
}
