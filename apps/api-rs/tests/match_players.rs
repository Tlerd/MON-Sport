mod booking_world;
mod common;
mod match_world;

use axum::http::StatusCode;
use booking_world::world;
use common::{DB_LOCK, MISSING, TestResult, message, send_owned, session_cookie};
use monsport_api::modules::database::Clock;
use serde_json::{Value, json};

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
