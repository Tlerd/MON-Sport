mod common;

use axum::http::StatusCode;
use common::{DB_LOCK, Harness, Reply, TestResult, at, message};
use monsport_api::modules::admin::stats_queries::{FROM, NOW, TO};
use monsport_api::modules::admin::stats_service::expiry_rate;
use serde_json::{Value, json};
use uuid::Uuid;

const WEEK: &str = "/api/admin/stats?date=2026-11-20";
const OUTSIDE: &str = "2026-11-01T10:00:00+07:00";

struct World {
    h: Harness,
    admin: Uuid,
    binh: Uuid,
    dung: Uuid,
    an: Uuid,
    chi: Uuid,
    lan: Uuid,
    mai: Uuid,
    venue_a: Uuid,
    venue_b: Uuid,
    a1: Uuid,
    a2: Uuid,
    slot: i32,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-11-20T05:00:00Z")?).await?;
    let admin = h.user("Quản trị", "0900000001", "ADMIN", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let dung = h.user("Dũng", "0912345679", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let chi = h.user("Chi", "0901234568", "USER", None).await?;
    let lan = h.user("Lan", "0901234569", "USER", None).await?;
    let mai = h.user("Mai", "0901234570", "USER", None).await?;
    sqlx::query(r#"UPDATE "User" SET "createdAt" = $1::timestamptz"#)
        .bind(OUTSIDE)
        .execute(&h.pool)
        .await?;
    let venue_a = h.venue(binh, "Cầu lông A", "0912345678", 360, 1380).await?;
    let venue_b = h.venue(dung, "Cầu lông B", "0912345679", 360, 1380).await?;
    let a1 = h.court(venue_a, "Sân 1", 80_000, 120_000).await?;
    let a2 = h.court(venue_a, "Sân 2", 80_000, 120_000).await?;
    Ok(World {
        h,
        admin,
        binh,
        dung,
        an,
        chi,
        lan,
        mai,
        venue_a,
        venue_b,
        a1,
        a2,
        slot: 0,
    })
}

#[derive(Clone, Copy)]
struct Booking {
    court: Option<Uuid>,
    who: Option<Uuid>,
    status: &'static str,
    source: &'static str,
    created: &'static str,
    start: Option<&'static str>,
    confirmed: Option<&'static str>,
    deadline: Option<&'static str>,
}

const BOOKING: Booking = Booking {
    court: None,
    who: None,
    status: "CONFIRMED",
    source: "APP",
    created: OUTSIDE,
    start: None,
    confirmed: None,
    deadline: None,
};

async fn booking(w: &mut World, data: Booking) -> TestResult<Uuid> {
    let id = Uuid::now_v7();
    w.slot += 1;
    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "customerPhone",
                                  "priceTotal", "createdAt", "confirmedAt", "confirmDeadline")
           SELECT $1::text::uuid, $2::text::uuid, s, s + interval '1 hour', $4::"BookingStatus", $5::"BookingSource",
                  $6::text::uuid, CASE WHEN $5 = 'PHONE' THEN '0987654321' END, 120000,
                  $7::timestamptz, $8::timestamptz, $9::timestamptz
           FROM (SELECT COALESCE($3::timestamptz, '2026-12-10T00:00:00Z'::timestamptz + $10::int * interval '2 hours') AS s) t"#,
    )
    .bind(id.to_string())
    .bind(data.court.unwrap_or(w.a1).to_string())
    .bind(data.start)
    .bind(data.status)
    .bind(data.source)
    .bind(data.who.unwrap_or(w.an).to_string())
    .bind(data.created)
    .bind(data.confirmed)
    .bind(data.deadline)
    .bind(w.slot)
    .execute(&w.h.pool)
    .await?;
    Ok(id)
}

async fn hosted(
    w: &World,
    booking: Uuid,
    host: Uuid,
    status: &str,
    created: &str,
) -> TestResult<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, 'BADMINTON'::"Sport", 4, 30000,
                   $4::"MatchStatus", 1, $5::timestamptz)"#,
    )
    .bind(id.to_string())
    .bind(booking.to_string())
    .bind(host.to_string())
    .bind(status)
    .bind(created)
    .execute(&w.h.pool)
    .await?;
    Ok(id)
}

async fn player(w: &World, game: Uuid, user: Uuid, status: &str, joined: &str) -> TestResult {
    sqlx::query(
        r#"INSERT INTO "MatchPlayer" ("matchId", "userId", status, "joinedAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::"MatchPlayerStatus", $4::timestamptz)"#,
    )
    .bind(game.to_string())
    .bind(user.to_string())
    .bind(status)
    .bind(joined)
    .execute(&w.h.pool)
    .await?;
    Ok(())
}

async fn stats(w: &World, path: &str) -> TestResult<Value> {
    let reply = w.h.call("GET", path, Some(w.admin), None).await?;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    Ok(reply.body)
}

async fn get(w: &World, who: Option<Uuid>, path: &str) -> TestResult<Reply> {
    w.h.call("GET", path, who, None).await
}

#[tokio::test]
async fn ac_1_counts_accounts_by_role_with_locked_and_without_deleted() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let locked = w.h.user("khóa", "0700000001", "USER", None).await?;
    let gone = w.h.user("xóa", "0700000002", "USER", None).await?;
    w.h.user("nv", "0700000003", "STAFF", Some(w.venue_a))
        .await?;
    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(locked.to_string())
        .execute(&w.h.pool)
        .await?;
    sqlx::query(r#"UPDATE "User" SET "deletedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(gone.to_string())
        .execute(&w.h.pool)
        .await?;
    let body = stats(&w, WEEK).await?;
    assert_eq!(
        body["accounts"],
        json!({ "ADMIN": 1, "OWNER": 2, "USER": 5, "STAFF": 1 })
    );
    Ok(())
}

#[tokio::test]
async fn ac_2_counts_new_users_of_the_vietnam_week_only() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let cases = [
        ("2026-11-15T17:30:00Z", "USER"),
        ("2026-11-19T10:00:00+07:00", "USER"),
        ("2026-11-22T16:59:59.999Z", "USER"),
        ("2026-11-15T10:00:00+07:00", "USER"),
        ("2026-11-22T17:00:00Z", "USER"),
        ("2026-11-18T10:00:00+07:00", "OWNER"),
    ];
    for (index, (created, role)) in cases.into_iter().enumerate() {
        let phone = format!("070000001{index}");
        let id = w.h.user("mới", &phone, role, None).await?;
        sqlx::query(r#"UPDATE "User" SET "createdAt" = $2::timestamptz WHERE id = $1::text::uuid"#)
            .bind(id.to_string())
            .bind(created)
            .execute(&w.h.pool)
            .await?;
    }
    assert_eq!(stats(&w, WEEK).await?["newUsers"], 3);
    Ok(())
}

#[tokio::test]
async fn ac_3_counts_an_active_user_once() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let mut w = world().await?;
    let in_week = Booking {
        created: "2026-11-17T10:00:00+07:00",
        ..BOOKING
    };
    booking(&mut w, in_week).await?;
    let phone = Booking {
        who: Some(w.binh),
        source: "PHONE",
        created: "2026-11-18T10:00:00+07:00",
        ..BOOKING
    };
    let first = booking(&mut w, phone).await?;
    let second = booking(&mut w, phone).await?;
    let hosted_at = "2026-11-19T10:00:00+07:00";
    let one = hosted(&w, first, w.lan, "OPEN", hosted_at).await?;
    let two = hosted(&w, second, w.dung, "OPEN", hosted_at).await?;
    player(&w, two, w.chi, "ACTIVE", "2026-11-18T10:00:00+07:00").await?;
    player(&w, one, w.an, "ACTIVE", "2026-11-20T10:00:00+07:00").await?;
    let old = Booking {
        created: OUTSIDE,
        ..phone
    };
    let third = booking(&mut w, old).await?;
    let late_at = "2026-11-25T10:00:00+07:00";
    let late = hosted(&w, third, w.mai, "OPEN", late_at).await?;
    player(&w, late, w.mai, "ACTIVE", late_at).await?;
    assert_eq!(stats(&w, WEEK).await?["activeUsers"], 3);
    Ok(())
}

#[tokio::test]
async fn ac_16_only_active_and_left_rows_make_an_active_user() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let mut w = world().await?;
    let phone = Booking {
        who: Some(w.binh),
        source: "PHONE",
        ..BOOKING
    };
    let base = booking(&mut w, phone).await?;
    let game = hosted(&w, base, w.dung, "OPEN", OUTSIDE).await?;
    let joined = "2026-11-18T10:00:00+07:00";
    player(&w, game, w.an, "PENDING", joined).await?;
    player(&w, game, w.chi, "REJECTED", joined).await?;
    assert_eq!(stats(&w, WEEK).await?["activeUsers"], 0);
    player(&w, game, w.mai, "ACTIVE", joined).await?;
    player(&w, game, w.lan, "LEFT", joined).await?;
    assert_eq!(stats(&w, WEEK).await?["activeUsers"], 2);
    Ok(())
}

#[tokio::test]
async fn ac_4_counts_confirmed_bookings_and_live_matches_of_each_venue() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let mut w = world().await?;
    let mut first = None;
    for (court, start) in [
        (w.a1, "2026-11-17T08:00:00+07:00"),
        (w.a1, "2026-11-17T10:00:00+07:00"),
        (w.a2, "2026-11-17T08:00:00+07:00"),
        (w.a2, "2026-11-17T10:00:00+07:00"),
    ] {
        let data = Booking {
            court: Some(court),
            start: Some(start),
            ..BOOKING
        };
        let id = booking(&mut w, data).await?;
        first.get_or_insert(id);
    }
    let data = Booking {
        status: "CANCELLED",
        start: Some("2026-11-17T14:00:00+07:00"),
        ..BOOKING
    };
    let cancelled = booking(&mut w, data).await?;
    let data = Booking {
        start: Some("2026-11-25T08:00:00+07:00"),
        ..BOOKING
    };
    booking(&mut w, data).await?;
    let data = Booking {
        court: Some(w.a2),
        status: "PENDING",
        start: Some("2026-11-18T15:00:00+07:00"),
        deadline: Some("2026-11-17T12:00:00+07:00"),
        ..BOOKING
    };
    let overdue = booking(&mut w, data).await?;
    hosted(&w, first.ok_or("booking")?, w.an, "OPEN", OUTSIDE).await?;
    hosted(&w, cancelled, w.chi, "CANCELLED", OUTSIDE).await?;
    hosted(&w, overdue, w.lan, "OPEN", OUTSIDE).await?;
    let body = stats(&w, WEEK).await?;
    assert_eq!(
        body["venues"],
        json!([
            { "venueId": w.venue_a, "venueName": "Cầu lông A", "bookingCount": 4, "matchCount": 1 },
            { "venueId": w.venue_b, "venueName": "Cầu lông B", "bookingCount": 0, "matchCount": 0 },
        ])
    );
    Ok(())
}

#[tokio::test]
async fn ac_5_averages_confirm_minutes_of_app_bookings() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let mut w = world().await?;
    let app = Booking {
        created: "2026-11-17T09:00:00+07:00",
        ..BOOKING
    };
    for confirmed in [
        "2026-11-17T09:10:00+07:00",
        "2026-11-17T09:20:00+07:00",
        "2026-11-17T09:45:00+07:00",
    ] {
        let data = Booking {
            confirmed: Some(confirmed),
            ..app
        };
        booking(&mut w, data).await?;
    }
    let phone = Booking {
        source: "PHONE",
        confirmed: Some("2026-11-17T19:00:00+07:00"),
        ..app
    };
    booking(&mut w, phone).await?;
    assert_eq!(stats(&w, WEEK).await?["avgConfirmMinutes"], 25);
    Ok(())
}

#[tokio::test]
async fn ac_6_expiry_rate_counts_expired_and_overdue_pending() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let mut w = world().await?;
    let plan = [
        ("CONFIRMED", 6, None),
        ("REJECTED", 2, None),
        ("EXPIRED", 1, None),
        ("PENDING", 1, Some("2026-11-17T12:00:00+07:00")),
        ("PENDING", 3, Some("2026-11-21T12:00:00+07:00")),
        ("CANCELLED", 4, None),
    ];
    for (status, count, deadline) in plan {
        for _ in 0..count {
            let data = Booking {
                status,
                created: "2026-11-17T09:00:00+07:00",
                deadline,
                ..BOOKING
            };
            booking(&mut w, data).await?;
        }
    }
    assert_eq!(stats(&w, WEEK).await?["expiryRate"], json!(0.2));
    Ok(())
}

#[test]
fn ac_6_expiry_rate_rounds_like_to_fixed_4() {
    for (expired, decided, rate) in [
        (0, 0, 0.0),
        (1, 32, 0.0313),
        (3, 32, 0.0938),
        (3, 20_000, 0.0001),
        (1, 3, 0.3333),
        (2, 3, 0.6667),
        (1, 1, 1.0),
    ] {
        assert_eq!(expiry_rate(expired, decided), rate, "{expired}/{decided}");
    }
}

#[tokio::test]
async fn ac_7_an_empty_week_gives_null_and_zero() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let body = stats(&w, WEEK).await?;
    assert_eq!(body["avgConfirmMinutes"], Value::Null);
    assert_eq!(body["expiryRate"], json!(0));
    assert_eq!(body["venues"].as_array().map(Vec::len), Some(2));
    Ok(())
}

#[tokio::test]
async fn ac_8_only_the_admin_reads_the_stats() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let user = get(&w, Some(w.an), WEEK).await?;
    assert_eq!(user.status, StatusCode::FORBIDDEN);
    let owner = get(&w, Some(w.binh), WEEK).await?;
    assert_eq!(owner.status, StatusCode::FORBIDDEN);
    assert_eq!(get(&w, None, WEEK).await?.status, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[tokio::test]
async fn ac_9_a_bad_date_gets_400_and_an_unknown_key_is_ignored() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for query in [
        "date=2026-13-45",
        "date=abc",
        "date=2026-02-30",
        "date=",
        "date=1999-12-31",
        "date=2026-11-20&date=2026-11-20",
    ] {
        let path = format!("/api/admin/stats?{query}");
        let res = get(&w, Some(w.admin), &path).await?;
        assert_eq!(res.status, StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(message(&res), "Tham số truy vấn không hợp lệ");
    }
    let body = stats(&w, "/api/admin/stats?date%5Ba%5D=1&other=2").await?;
    assert_eq!(body["date"], "2026-11-20");
    Ok(())
}

#[tokio::test]
async fn ac_10_reading_the_stats_writes_nothing() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let mut w = world().await?;
    let data = Booking {
        status: "PENDING",
        created: "2026-11-17T09:00:00+07:00",
        deadline: Some("2026-11-18T09:00:00+07:00"),
        ..BOOKING
    };
    let overdue = booking(&mut w, data).await?;
    stats(&w, "/api/admin/stats").await?;
    let status: String =
        sqlx::query_scalar(r#"SELECT status::text FROM "Booking" WHERE id = $1::text::uuid"#)
            .bind(overdue.to_string())
            .fetch_one(&w.h.pool)
            .await?;
    assert_eq!(status, "PENDING");
    Ok(())
}

#[tokio::test]
async fn ac_11_the_week_ends_at_monday_midnight_in_vietnam() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let mut w = world().await?;
    let sunday = Booking {
        start: Some("2026-11-22T23:30:00+07:00"),
        ..BOOKING
    };
    booking(&mut w, sunday).await?;
    let monday = Booking {
        court: Some(w.a2),
        start: Some("2026-11-23T00:00:00+07:00"),
        ..BOOKING
    };
    booking(&mut w, monday).await?;
    assert_eq!(stats(&w, WEEK).await?["venues"][0]["bookingCount"], 1);
    Ok(())
}

#[tokio::test]
async fn ac_12_the_default_date_is_today_in_vietnam() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    w.h.clock.set(at("2026-11-22T17:30:00Z")?);
    let body = stats(&w, "/api/admin/stats").await?;
    assert_eq!(body["date"], "2026-11-23");
    assert_eq!(body["weekStart"], "2026-11-23");
    assert_eq!(body["weekEnd"], "2026-11-29");
    Ok(())
}

#[test]
fn ac_stats_queries_cast_timestamps_to_timestamptz_3() {
    assert_eq!(
        FROM,
        "to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)"
    );
    assert_eq!(
        TO,
        "to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)"
    );
    assert_eq!(
        NOW,
        "to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)"
    );
}
