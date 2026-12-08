mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{
    DB_LOCK, Harness, MISSING, Reply, TestResult, at, message, send_owned, session_cookie,
};
use monsport_api::error::AppError;
use monsport_api::modules::admin::db_errors::is_hours_violation;
use monsport_api::modules::database::Clock;
use serde_json::{Value, json};
use tokio::task::JoinSet;
use tower::ServiceExt;
use uuid::Uuid;

struct World {
    h: Harness,
    admin: Uuid,
    binh: Uuid,
    dung: Uuid,
    giang: Uuid,
    an: Uuid,
    venue_a: Uuid,
    court_1: Uuid,
    court_2: Uuid,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-10-17T10:00:00+07:00")?).await?;
    let admin = h.user("admin", "0900000000", "ADMIN", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let dung = h.user("Dũng", "0912345679", "OWNER", None).await?;
    let giang = h.user("Giang", "0912345681", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let venue_a = h.venue(binh, "Cầu lông A", "0912345678", 360, 1380).await?;
    h.venue(dung, "Cầu lông B", "0912345679", 360, 1380).await?;
    let court_1 = h.court(venue_a, "Sân 1", 80_000, 120_000).await?;
    let court_2 = h.court(venue_a, "Sân 2", 80_000, 120_000).await?;
    Ok(World {
        h,
        admin,
        binh,
        dung,
        giang,
        an,
        venue_a,
        court_1,
        court_2,
    })
}

fn venue_c(owner: Uuid) -> Value {
    json!({ "ownerId": owner, "name": "Cầu lông C", "address": "12 Lê Lợi", "phone": "0912345681", "opensAt": 360, "closesAt": 1380 })
}

fn court(name: &str) -> Value {
    json!({ "name": name, "sport": "BADMINTON", "priceNormal": 80_000, "pricePeak": 120_000 })
}

async fn admin(w: &World, method: &str, path: &str, body: Value) -> TestResult<Reply> {
    let body = (!body.is_null()).then_some(body);
    w.h.call(method, path, Some(w.admin), body).await
}

fn refused(reply: &Reply, status: StatusCode, text: &str) {
    assert_eq!(reply.status, status);
    assert_eq!(message(reply), text);
}

#[tokio::test]
async fn ac_15_the_admin_creates_a_venue_with_courts_and_the_public_list_shows_it() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let venue = admin(&w, "POST", "/api/admin/venues", venue_c(w.giang)).await?;
    assert_eq!(venue.status, StatusCode::CREATED);
    let id = venue.body["id"].as_str().ok_or("id")?.to_owned();
    assert_eq!(
        venue.body,
        json!({ "id": id, "name": "Cầu lông C", "address": "12 Lê Lợi", "phone": "0912345681", "opensAt": 360, "closesAt": 1380, "courts": [], "owner": { "id": w.giang, "name": "Giang", "phone": "0912345681" } })
    );
    let path = format!("/api/admin/venues/{id}/courts");
    for name in ["Sân 1", "Sân 2"] {
        let res = admin(&w, "POST", &path, court(name)).await?;
        assert_eq!(res.status, StatusCode::CREATED);
        let mut expected = court(name);
        expected["id"] = res.body["id"].clone();
        assert_eq!(res.body, expected);
    }
    let list = w.h.call("GET", "/api/venues", None, None).await?;
    assert_eq!(list.body[2]["name"], "Cầu lông C");
    assert_eq!(list.body[2]["courts"][1]["name"], "Sân 2");
    Ok(())
}

#[tokio::test]
async fn ac_16_an_owner_sees_only_own_venues() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    admin(&w, "POST", "/api/admin/venues", venue_c(w.giang)).await?;
    let mine =
        w.h.call("GET", "/api/owner/venues", Some(w.giang), None)
            .await?;
    assert_eq!(mine.body.as_array().map(Vec::len), Some(1));
    assert_eq!(mine.body[0]["name"], "Cầu lông C");
    Ok(())
}

#[tokio::test]
async fn ac_17_a_venue_owner_that_is_not_an_owner_account_gets_400() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for owner in [w.an, Uuid::parse_str(MISSING)?] {
        let res = admin(&w, "POST", "/api/admin/venues", venue_c(owner)).await?;
        refused(&res, StatusCode::BAD_REQUEST, "Chủ sân không hợp lệ");
    }
    assert_eq!(w.h.count(r#"SELECT count(*) FROM "Venue""#).await?, 2);
    Ok(())
}

#[tokio::test]
async fn ac_18_a_venue_that_closes_before_it_opens_gets_400() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let mut body = venue_c(w.giang);
    body["opensAt"] = json!(1380);
    body["closesAt"] = json!(360);
    let res = admin(&w, "POST", "/api/admin/venues", body).await?;
    refused(
        &res,
        StatusCode::BAD_REQUEST,
        "Giờ đóng cửa phải sau giờ mở cửa",
    );
    Ok(())
}

#[tokio::test]
async fn ac_30_hours_off_the_grid_and_a_zero_price_get_400() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let mut grid = venue_c(w.giang);
    grid["opensAt"] = json!(375);
    let res = admin(&w, "POST", "/api/admin/venues", grid).await?;
    refused(&res, StatusCode::BAD_REQUEST, "Giờ phải theo bước 30 phút");
    let mut free = court("Sân 3");
    free["priceNormal"] = json!(0);
    let path = format!("/api/admin/venues/{}/courts", w.venue_a);
    let res = admin(&w, "POST", &path, free).await?;
    refused(&res, StatusCode::BAD_REQUEST, "Giá phải lớn hơn 0");
    Ok(())
}

#[tokio::test]
async fn ac_19_a_partial_update_is_checked_against_the_stored_venue() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/admin/venues/{}", w.venue_a);
    let hours = admin(&w, "PATCH", &path, json!({ "closesAt": 300 })).await?;
    refused(
        &hours,
        StatusCode::BAD_REQUEST,
        "Giờ đóng cửa phải sau giờ mở cửa",
    );
    let owner = admin(&w, "PATCH", &path, json!({ "ownerId": w.an })).await?;
    refused(&owner, StatusCode::BAD_REQUEST, "Chủ sân không hợp lệ");
    let row: (String, i32) = sqlx::query_as(
        r#"SELECT "ownerId"::text, "closesAt" FROM "Venue" WHERE id = $1::text::uuid"#,
    )
    .bind(w.venue_a.to_string())
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(row, (w.binh.to_string(), 1380));
    Ok(())
}

#[tokio::test]
async fn ac_20_a_taken_court_name_gets_409_on_create_and_rename() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/admin/venues/{}/courts", w.venue_a);
    let created = admin(&w, "POST", &path, court("Sân 1")).await?;
    refused(
        &created,
        StatusCode::CONFLICT,
        "Tên sân đã có trong đơn vị này",
    );
    let path = format!("/api/admin/courts/{}", w.court_2);
    let renamed = admin(&w, "PATCH", &path, json!({ "name": "Sân 1" })).await?;
    refused(
        &renamed,
        StatusCode::CONFLICT,
        "Tên sân đã có trong đơn vị này",
    );
    Ok(())
}

#[tokio::test]
async fn ac_21_the_admin_changes_a_price_and_the_closing_time() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/admin/courts/{}", w.court_1);
    let changed = admin(&w, "PATCH", &path, json!({ "pricePeak": 150_000 })).await?;
    assert_eq!(changed.status, StatusCode::OK);
    assert_eq!(changed.body["priceNormal"], 80_000);
    assert_eq!(changed.body["pricePeak"], 150_000);
    let path = format!("/api/admin/venues/{}", w.venue_a);
    let venue = admin(&w, "PATCH", &path, json!({ "closesAt": 1320 })).await?;
    assert_eq!(venue.status, StatusCode::OK);
    assert_eq!(venue.body["closesAt"], 1320);
    assert_eq!(venue.body["owner"]["name"], "Bình");
    Ok(())
}

#[tokio::test]
async fn ac_22_only_the_admin_reaches_the_venue_routes() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let routes = [
        ("GET", "/api/admin/venues".to_owned(), None),
        (
            "POST",
            "/api/admin/venues".to_owned(),
            Some(venue_c(w.giang)),
        ),
        (
            "PATCH",
            format!("/api/admin/venues/{}", w.venue_a),
            Some(json!({ "closesAt": 1320 })),
        ),
        (
            "POST",
            format!("/api/admin/venues/{}/courts", w.venue_a),
            Some(court("Sân 3")),
        ),
        (
            "PATCH",
            format!("/api/admin/courts/{}", w.court_1),
            Some(json!({ "pricePeak": 150_000 })),
        ),
    ];
    for (method, path, body) in routes {
        for who in [w.binh, w.an] {
            let res = w.h.call(method, &path, Some(who), body.clone()).await?;
            assert_eq!(res.status, StatusCode::FORBIDDEN, "{path}");
        }
        let guest = w.h.call(method, &path, None, body).await?;
        assert_eq!(guest.status, StatusCode::UNAUTHORIZED, "{path}");
    }
    assert_eq!(w.h.count(r#"SELECT count(*) FROM "Venue""#).await?, 2);
    assert_eq!(w.h.count(r#"SELECT count(*) FROM "Court""#).await?, 2);
    Ok(())
}

#[tokio::test]
async fn ac_19_parallel_updates_of_different_fields_are_all_kept() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let cookie = session_cookie(w.admin, w.h.clock.now())?;
    let path = format!("/api/admin/venues/{}", w.venue_a);
    let mut tasks = JoinSet::new();
    for body in [
        json!({ "opensAt": 420 }),
        json!({ "address": "99 Trần Phú" }),
        json!({ "closesAt": 1320 }),
    ] {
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
    let row: (i32, String, i32) = sqlx::query_as(
        r#"SELECT "opensAt", address, "closesAt" FROM "Venue" WHERE id = $1::text::uuid"#,
    )
    .bind(w.venue_a.to_string())
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(row, (420, "99 Trần Phú".to_owned(), 1320));
    Ok(())
}

#[tokio::test]
async fn ac_19_a_venue_moves_to_another_owner_but_not_to_a_locked_one() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/admin/venues/{}", w.venue_a);
    let moved = admin(&w, "PATCH", &path, json!({ "ownerId": w.giang })).await?;
    assert_eq!(moved.body["owner"]["name"], "Giang");
    let old =
        w.h.call("GET", "/api/owner/venues", Some(w.binh), None)
            .await?;
    assert_eq!(old.body, json!([]));
    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(w.dung.to_string())
        .execute(&w.h.pool)
        .await?;
    let res = admin(&w, "PATCH", &path, json!({ "ownerId": w.dung })).await?;
    refused(&res, StatusCode::BAD_REQUEST, "Chủ sân không hợp lệ");
    Ok(())
}

#[tokio::test]
async fn ac_18_only_the_hours_check_counts_as_an_hours_violation() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for (sql, id, expected) in [
        (
            r#"UPDATE "Venue" SET "closesAt" = 300 WHERE id = $1::text::uuid"#,
            w.venue_a,
            true,
        ),
        (
            r#"UPDATE "Court" SET "priceNormal" = 0 WHERE id = $1::text::uuid"#,
            w.court_1,
            false,
        ),
    ] {
        let error = sqlx::query(sql)
            .bind(id.to_string())
            .execute(&w.h.pool)
            .await
            .err()
            .ok_or("the check did not fail")?;
        assert_eq!(is_hours_violation(&AppError::Db(error)), expected);
    }
    Ok(())
}

#[tokio::test]
async fn ac_15_lists_every_venue_with_its_owner() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = admin(&w, "GET", "/api/admin/venues", Value::Null).await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body[0]["name"], "Cầu lông A");
    assert_eq!(res.body[0]["owner"]["name"], "Bình");
    assert_eq!(res.body[1]["owner"]["name"], "Dũng");
    Ok(())
}

#[tokio::test]
async fn ac_21_unknown_ids_fixed_sport_and_price_limit() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/admin/venues/{MISSING}");
    let res = admin(&w, "PATCH", &path, json!({ "closesAt": 1320 })).await?;
    refused(&res, StatusCode::NOT_FOUND, "Không tìm thấy đơn vị");
    let res = admin(&w, "POST", &format!("{path}/courts"), court("Sân 1")).await?;
    refused(&res, StatusCode::NOT_FOUND, "Không tìm thấy đơn vị");
    let path = format!("/api/admin/courts/{MISSING}");
    let res = admin(&w, "PATCH", &path, json!({ "pricePeak": 1 })).await?;
    refused(&res, StatusCode::NOT_FOUND, "Không tìm thấy sân");
    let path = format!("/api/admin/courts/{}", w.court_1);
    let res = admin(&w, "PATCH", &path, json!({ "sport": "FOOTBALL" })).await?;
    refused(&res, StatusCode::BAD_REQUEST, "Dữ liệu không hợp lệ");
    let res = admin(&w, "PATCH", &path, json!({ "pricePeak": 10_000_001 })).await?;
    refused(
        &res,
        StatusCode::BAD_REQUEST,
        "Giá tối đa 10.000.000đ một giờ",
    );
    let res = admin(
        &w,
        "PATCH",
        "/api/admin/venues/abc",
        json!({ "closesAt": 1320 }),
    )
    .await?;
    refused(&res, StatusCode::BAD_REQUEST, "Dữ liệu không hợp lệ");
    Ok(())
}

async fn raw_patch(w: &World, path: &str, headers: &[(&str, &str)]) -> TestResult<StatusCode> {
    let cookie = session_cookie(w.admin, w.h.clock.now())?;
    let mut builder = Request::builder()
        .method("PATCH")
        .uri(path)
        .header("cookie", cookie);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let response =
        w.h.app
            .clone()
            .oneshot(builder.body(Body::empty())?)
            .await?;
    Ok(response.status())
}

#[tokio::test]
async fn ac_21_a_patch_without_a_json_body_is_refused() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for path in [
        format!("/api/admin/venues/{}", w.venue_a),
        format!("/api/admin/courts/{}", w.court_1),
    ] {
        let res = admin(&w, "PATCH", &path, Value::Null).await?;
        refused(&res, StatusCode::BAD_REQUEST, "Dữ liệu không hợp lệ");
        let text = [("content-type", "text/plain"), ("content-length", "0")];
        assert_eq!(raw_patch(&w, &path, &text).await?, StatusCode::BAD_REQUEST);
        let bare = [("content-type", "application/json")];
        assert_eq!(raw_patch(&w, &path, &bare).await?, StatusCode::BAD_REQUEST);
        let framed = [
            ("content-type", "application/json"),
            ("content-length", "0"),
        ];
        assert_eq!(raw_patch(&w, &path, &framed).await?, StatusCode::OK);
    }
    Ok(())
}

#[tokio::test]
async fn ac_21_venue_and_court_names_count_code_points() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let path = format!("/api/admin/venues/{}", w.venue_a);
    let name = "\u{1F600}".repeat(100);
    let res = admin(&w, "PATCH", &path, json!({ "name": name })).await?;
    assert_eq!(res.status, StatusCode::OK);
    let path = format!("/api/admin/courts/{}", w.court_1);
    let name = "\u{1F600}".repeat(50);
    let res = admin(&w, "PATCH", &path, json!({ "name": name })).await?;
    assert_eq!(res.status, StatusCode::OK);
    Ok(())
}
