use std::error::Error;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router};
use monsport_api::modules::database::{Clock, health_pool, main_pool};
use monsport_api::modules::venues::availability_service::{AVAILABILITY_SQL, get_availability};
use monsport_api::modules::venues::venues_service::search_venues;
use monsport_api::shared::booking_time::to_unix_ms;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tokio::sync::Mutex as AsyncMutex;
use tower::ServiceExt;
use uuid::Uuid;

const MISSING: &str = "0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";

static DB_LOCK: AsyncMutex<()> = AsyncMutex::const_new(());

struct FixedClock(Mutex<OffsetDateTime>);

impl FixedClock {
    fn new(at: OffsetDateTime) -> Self {
        Self(Mutex::new(at))
    }

    fn set(&self, at: OffsetDateTime) {
        if let Ok(mut guard) = self.0.lock() {
            *guard = at;
        }
    }
}

impl Clock for FixedClock {
    fn now(&self) -> OffsetDateTime {
        match self.0.lock() {
            Ok(guard) => *guard,
            Err(_) => OffsetDateTime::UNIX_EPOCH,
        }
    }
}

fn db_url() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgresql://monsport:monsport@localhost:55432/monsport_test".to_owned()
    })
}

fn vn(day: &str, hhmm: &str) -> Result<OffsetDateTime, Box<dyn Error>> {
    Ok(OffsetDateTime::parse(
        &format!("2026-11-{day}T{hhmm}:00+07:00"),
        &Rfc3339,
    )?)
}

fn vn_iso(day: &str, hhmm: &str) -> Result<String, Box<dyn Error>> {
    let dt = vn(day, hhmm)?.to_offset(time::UtcOffset::UTC);
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        dt.year(),
        u8::from(dt.month()),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
        dt.millisecond()
    ))
}

fn range_json(day: &str, from: &str, to: &str) -> Result<Value, Box<dyn Error>> {
    Ok(json!({ "startAt": vn_iso(day, from)?, "endAt": vn_iso(day, to)? }))
}

struct Fixtures {
    pool: PgPool,
    clock: Arc<FixedClock>,
    app: Router,
    binh_id: Uuid,
    an_id: Uuid,
    venue_a_id: Uuid,
    venue_b_id: Uuid,
    a1_id: Uuid,
    a2_id: Uuid,
    b1_id: Uuid,
}

async fn setup() -> Result<Fixtures, Box<dyn Error>> {
    let url = db_url();
    let pool = main_pool(&url, 2)?;
    let health = health_pool(&url, 1)?;
    let clock = Arc::new(FixedClock::new(vn("20", "10:00")?));
    let app = build_router(AppState::new(pool.clone(), health, clock.clone()));

    sqlx::query(r#"TRUNCATE "Booking", "Court", "Venue", "User", "AuthThrottle" CASCADE"#)
        .execute(&pool)
        .await?;

    let binh_id = Uuid::now_v7();
    let dung_id = Uuid::now_v7();
    let an_id = Uuid::now_v7();

    for (id, name, phone, role) in [
        (binh_id, "Bình", "0912345678", "OWNER"),
        (dung_id, "Dũng", "0912345679", "OWNER"),
        (an_id, "An", "0901234567", "USER"),
    ] {
        sqlx::query(
            r#"INSERT INTO "User" (id, name, phone, role) VALUES ($1::text::uuid, $2, $3, $4::"Role")"#,
        )
        .bind(id.to_string())
        .bind(name)
        .bind(phone)
        .bind(role)
        .execute(&pool)
        .await?;
    }

    let venue_a_id = Uuid::now_v7();
    let venue_b_id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt") VALUES ($1::text::uuid, $2::text::uuid, $3, $4, $5, $6, $7)"#,
    )
    .bind(venue_a_id.to_string())
    .bind(binh_id.to_string())
    .bind("Cầu lông A")
    .bind("A")
    .bind("0912345678")
    .bind(360_i32)
    .bind(1380_i32)
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt") VALUES ($1::text::uuid, $2::text::uuid, $3, $4, $5, $6, $7)"#,
    )
    .bind(venue_b_id.to_string())
    .bind(dung_id.to_string())
    .bind("Cầu lông B")
    .bind("B")
    .bind("0912345679")
    .bind(480_i32)
    .bind(1440_i32)
    .execute(&pool)
    .await?;

    let a1_id = Uuid::now_v7();
    let a2_id = Uuid::now_v7();
    let b1_id = Uuid::now_v7();
    for (id, venue_id, name) in [
        (a2_id, venue_a_id, "Sân 2"),
        (a1_id, venue_a_id, "Sân 1"),
        (b1_id, venue_b_id, "Sân 1"),
    ] {
        sqlx::query(
            r#"INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak") VALUES ($1::text::uuid, $2::text::uuid, $3, 'BADMINTON'::"Sport", 80000, 120000)"#,
        )
        .bind(id.to_string())
        .bind(venue_id.to_string())
        .bind(name)
        .execute(&pool)
        .await?;
    }

    Ok(Fixtures {
        pool,
        clock,
        app,
        binh_id,
        an_id,
        venue_a_id,
        venue_b_id,
        a1_id,
        a2_id,
        b1_id,
    })
}

async fn insert_booking_range(
    f: &Fixtures,
    court_id: Uuid,
    start_at: OffsetDateTime,
    end_at: OffsetDateTime,
    status: &str,
    confirm_deadline: Option<OffsetDateTime>,
) -> Result<Uuid, Box<dyn Error>> {
    let id = Uuid::now_v7();
    let start_ms = i64::try_from(to_unix_ms(start_at))?;
    let end_ms = i64::try_from(to_unix_ms(end_at))?;
    let deadline_ms = confirm_deadline
        .map(|dt| i64::try_from(to_unix_ms(dt)))
        .transpose()?;
    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal", "confirmDeadline") VALUES ($1::text::uuid, $2::text::uuid, to_timestamp($3::bigint::double precision / 1000)::timestamptz(3), to_timestamp($4::bigint::double precision / 1000)::timestamptz(3), $5::"BookingStatus", 'APP'::"BookingSource", $6::text::uuid, 80000, to_timestamp($7::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(id.to_string())
    .bind(court_id.to_string())
    .bind(start_ms)
    .bind(end_ms)
    .bind(status)
    .bind(f.an_id.to_string())
    .bind(deadline_ms)
    .execute(&f.pool)
    .await?;
    Ok(id)
}

async fn insert_booking(
    f: &Fixtures,
    court_id: Uuid,
    day: &str,
    from: &str,
    to: &str,
    status: &str,
    confirm_deadline: Option<OffsetDateTime>,
) -> Result<Uuid, Box<dyn Error>> {
    insert_booking_range(
        f,
        court_id,
        vn(day, from)?,
        vn(day, to)?,
        status,
        confirm_deadline,
    )
    .await
}

async fn get_json(app: &Router, path: &str) -> Result<(StatusCode, Value), Box<dyn Error>> {
    let req = Request::get(path).body(Body::empty())?;
    let res = app.clone().oneshot(req).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes)?))
}

#[tokio::test]
async fn list_venues_matches_nestjs_shape_ordering_and_ignores_query() -> Result<(), Box<dyn Error>>
{
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;

    let (status, body) = get_json(&f.app, "/api/venues?sport=FOOTBALL&name=nonexistent").await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!([
            {
                "id": f.venue_a_id,
                "name": "Cầu lông A",
                "address": "A",
                "phone": "0912345678",
                "opensAt": 360,
                "closesAt": 1380,
                "courts": [
                    { "id": f.a1_id, "name": "Sân 1", "sport": "BADMINTON", "priceNormal": 80000, "pricePeak": 120000 },
                    { "id": f.a2_id, "name": "Sân 2", "sport": "BADMINTON", "priceNormal": 80000, "pricePeak": 120000 }
                ]
            },
            {
                "id": f.venue_b_id,
                "name": "Cầu lông B",
                "address": "B",
                "phone": "0912345679",
                "opensAt": 480,
                "closesAt": 1440,
                "courts": [
                    { "id": f.b1_id, "name": "Sân 1", "sport": "BADMINTON", "priceNormal": 80000, "pricePeak": 120000 }
                ]
            }
        ])
    );

    sqlx::query(r#"TRUNCATE "Booking", "Court", "Venue", "User", "AuthThrottle" CASCADE"#)
        .execute(&f.pool)
        .await?;
    let (empty_status, empty_body) = get_json(&f.app, "/api/venues").await?;
    assert_eq!(empty_status, StatusCode::OK);
    assert_eq!(empty_body, json!([]));
    Ok(())
}

#[tokio::test]
async fn ac_1_court_without_bookings_is_free_all_day_with_five_keys() -> Result<(), Box<dyn Error>>
{
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    let (status, body) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-21", f.a1_id),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let obj = body.as_object().ok_or("expected object")?;
    let mut keys: Vec<&str> = obj.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, vec!["closesAt", "courtId", "date", "free", "opensAt"]);
    assert_eq!(
        body,
        json!({
            "courtId": f.a1_id,
            "date": "2026-11-21",
            "opensAt": 360,
            "closesAt": 1380,
            "free": [{ "startAt": "2026-11-20T23:00:00.000Z", "endAt": "2026-11-21T16:00:00.000Z" }]
        })
    );
    Ok(())
}

#[tokio::test]
async fn ac_2_confirmed_booking_cuts_today_and_before_opening() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    insert_booking(&f, f.a1_id, "20", "19:00", "20:00", "CONFIRMED", None).await?;
    let (status, body) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-20", f.a1_id),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["free"],
        json!([
            range_json("20", "10:30", "19:00")?,
            range_json("20", "20:00", "23:00")?
        ])
    );

    insert_booking(&f, f.a1_id, "21", "07:00", "09:00", "CONFIRMED", None).await?;
    sqlx::query(r#"UPDATE "Venue" SET "opensAt" = 480"#)
        .execute(&f.pool)
        .await?;
    let (s2, b2) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-21", f.a1_id),
    )
    .await?;
    assert_eq!(s2, StatusCode::OK);
    assert_eq!(b2["free"], json!([range_json("21", "09:00", "23:00")?]));
    Ok(())
}

#[tokio::test]
async fn ac_3_pending_holds_until_deadline_without_db_writes() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    let pending_id = insert_booking(
        &f,
        f.a1_id,
        "20",
        "20:00",
        "21:00",
        "PENDING",
        Some(vn("20", "12:00")?),
    )
    .await?;

    let (_, b1) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-20", f.a1_id),
    )
    .await?;
    assert_eq!(
        b1["free"],
        json!([
            range_json("20", "10:30", "20:00")?,
            range_json("20", "21:00", "23:00")?
        ])
    );

    f.clock.set(vn("20", "12:00")?);
    let (_, b2) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-20", f.a1_id),
    )
    .await?;
    assert_eq!(
        b2["free"],
        json!([
            range_json("20", "12:30", "20:00")?,
            range_json("20", "21:00", "23:00")?
        ])
    );

    f.clock
        .set(vn("20", "12:00")? + time::Duration::microseconds(500));
    let (_, b_subms) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-20", f.a1_id),
    )
    .await?;
    assert_eq!(
        b_subms["free"],
        json!([
            range_json("20", "12:30", "20:00")?,
            range_json("20", "21:00", "23:00")?
        ])
    );

    f.clock.set(vn("20", "12:00")? + time::Duration::seconds(1));
    let (_, b3) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-20", f.a1_id),
    )
    .await?;
    assert_eq!(b3["free"], json!([range_json("20", "12:30", "23:00")?]));

    let status_after: String =
        sqlx::query_scalar(r#"SELECT status::text FROM "Booking" WHERE id = $1::text::uuid"#)
            .bind(pending_id.to_string())
            .fetch_one(&f.pool)
            .await?;
    assert_eq!(status_after, "PENDING");
    Ok(())
}

#[tokio::test]
async fn ac_4_rejected_expired_cancelled_do_not_hold_time() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    for status in ["REJECTED", "EXPIRED", "CANCELLED"] {
        insert_booking(&f, f.a1_id, "20", "20:00", "21:00", status, None).await?;
    }
    let (_, body) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-20", f.a1_id),
    )
    .await?;
    assert_eq!(body["free"], json!([range_json("20", "10:30", "23:00")?]));
    Ok(())
}

#[tokio::test]
async fn ac_5_adjacent_bookings_leave_no_gap() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    insert_booking(&f, f.a1_id, "20", "19:00", "20:00", "CONFIRMED", None).await?;
    insert_booking(&f, f.a1_id, "20", "20:00", "21:00", "CONFIRMED", None).await?;
    let (_, body) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-20", f.a1_id),
    )
    .await?;
    assert_eq!(
        body["free"],
        json!([
            range_json("20", "10:30", "19:00")?,
            range_json("20", "21:00", "23:00")?
        ])
    );
    Ok(())
}

#[tokio::test]
async fn ac_6_gap_shorter_than_one_hour_is_not_free() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    insert_booking(&f, f.a1_id, "21", "06:00", "09:30", "CONFIRMED", None).await?;
    insert_booking(&f, f.a1_id, "21", "10:00", "23:00", "CONFIRMED", None).await?;
    let (_, body) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-21", f.a1_id),
    )
    .await?;
    assert_eq!(body["free"], json!([]));
    Ok(())
}

#[tokio::test]
async fn ac_7_past_day_after_closing_and_years_0000_0001_answer_200_empty()
-> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    let (_, past) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-19", f.a1_id),
    )
    .await?;
    assert_eq!(past["free"], json!([]));

    f.clock.set(vn("20", "23:10")?);
    let (_, after_close) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-20", f.a1_id),
    )
    .await?;
    assert_eq!(after_close["free"], json!([]));

    for date in ["0000-01-01", "0001-01-01", "1999-12-31"] {
        let (status, body) = get_json(
            &f.app,
            &format!("/api/courts/{}/availability?date={date}", f.a1_id),
        )
        .await?;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["date"], json!(date));
        assert_eq!(body["free"], json!([]));
    }
    Ok(())
}

#[tokio::test]
async fn ac_8_other_court_ignored_and_closing_24_ends_next_day_midnight()
-> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    insert_booking(&f, f.a2_id, "21", "19:00", "20:00", "CONFIRMED", None).await?;
    let (_, a1) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-21", f.a1_id),
    )
    .await?;
    assert_eq!(a1["free"], json!([range_json("21", "06:00", "23:00")?]));

    let (status, b1) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-21", f.b1_id),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(b1["opensAt"], json!(480));
    assert_eq!(b1["closesAt"], json!(1440));
    assert_eq!(
        b1["free"],
        json!([{ "startAt": "2026-11-21T01:00:00.000Z", "endAt": "2026-11-21T17:00:00.000Z" }])
    );
    Ok(())
}

#[tokio::test]
async fn ac_9_unknown_court_404_and_invalid_id_or_query_400() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;

    let (status_404, body_404) = get_json(
        &f.app,
        &format!("/api/courts/{MISSING}/availability?date=2026-11-21"),
    )
    .await?;
    assert_eq!(status_404, StatusCode::NOT_FOUND);
    assert_eq!(
        body_404,
        json!({ "message": "Không tìm thấy sân", "error": "Not Found", "statusCode": 404 })
    );

    for path in [
        "/api/courts/abc/availability?date=2026-11-21".to_owned(),
        "/api/courts/11111111-1111-0111-8111-111111111111/availability?date=2026-11-21".to_owned(),
        format!("/api/courts/{}/availability?date=2026-13-45", f.a1_id),
        format!("/api/courts/{}/availability?date=21-11-2026", f.a1_id),
        format!("/api/courts/{}/availability", f.a1_id),
        format!("/api/courts/{}/availability?date=2026-11-21&x=1", f.a1_id),
        format!(
            "/api/courts/{}/availability?date=2026-11-21&date=2026-11-22",
            f.a1_id
        ),
    ] {
        let (status_400, body_400) = get_json(&f.app, &path).await?;
        assert_eq!(status_400, StatusCode::BAD_REQUEST, "path={path}");
        assert_eq!(
            body_400,
            json!({ "message": "Dữ liệu không hợp lệ", "error": "Bad Request", "statusCode": 400 }),
            "path={path}"
        );
    }
    Ok(())
}

#[tokio::test]
async fn ac_10_availability_body_has_no_customer_data() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "customerName", "customerPhone", "priceTotal") VALUES ($1::text::uuid, $2::text::uuid, to_timestamp($3::bigint::double precision / 1000)::timestamptz(3), to_timestamp($4::bigint::double precision / 1000)::timestamptz(3), 'CONFIRMED'::"BookingStatus", 'PHONE'::"BookingSource", $5::text::uuid, 'Chú Tư', '0987654321', 80000)"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(f.a1_id.to_string())
    .bind(i64::try_from(to_unix_ms(vn("21", "19:00")?))?)
    .bind(i64::try_from(to_unix_ms(vn("21", "20:00")?))?)
    .bind(f.binh_id.to_string())
    .execute(&f.pool)
    .await?;

    let (status, body) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-21", f.a1_id),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let text = body.to_string();
    for secret in [
        "Chú Tư",
        "0987654321",
        &f.binh_id.to_string(),
        &f.an_id.to_string(),
        "customer",
        "createdById",
        "status",
        "priceTotal",
    ] {
        assert!(!text.contains(secret), "body leaked {secret}");
    }
    Ok(())
}

#[test]
fn ac_10a_availability_query_selects_only_start_at_and_end_at() {
    let upper = AVAILABILITY_SQL.to_ascii_uppercase();
    let outer_select = upper.find("SELECT ").unwrap_or(usize::MAX);
    let outer_from = upper.find(r#" FROM "COURT""#).unwrap_or(0);
    assert!(outer_select < outer_from);
    let outer_projection = AVAILABILITY_SQL[outer_select + 7..outer_from].trim();
    assert_eq!(
        outer_projection,
        r#"c.id::text, v."opensAt", v."closesAt", b."startAt", b."endAt""#
    );

    let booking_from = upper.find(r#" FROM "BOOKING""#).unwrap_or(0);
    let booking_select = upper[..booking_from].rfind("SELECT ").unwrap_or(usize::MAX);
    assert!(booking_select < booking_from);
    let booking_projection = AVAILABILITY_SQL[booking_select + 7..booking_from].trim();
    assert_eq!(
        booking_projection,
        r#"(EXTRACT(EPOCH FROM bk."startAt") * 1000)::bigint AS "startAt", (EXTRACT(EPOCH FROM bk."endAt") * 1000)::bigint AS "endAt""#
    );
}

#[tokio::test]
async fn boundary_bookings_ending_at_open_or_starting_at_close_do_not_cut_day()
-> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    insert_booking(&f, f.a1_id, "21", "05:00", "06:00", "CONFIRMED", None).await?;
    insert_booking_range(
        &f,
        f.a1_id,
        vn("21", "23:00")?,
        vn("22", "00:00")?,
        "CONFIRMED",
        None,
    )
    .await?;

    let (status, body) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-21", f.a1_id),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["free"], json!([range_json("21", "06:00", "23:00")?]));

    insert_booking_range(
        &f,
        f.a1_id,
        vn("22", "06:00")?,
        vn("23", "07:00")?,
        "CONFIRMED",
        None,
    )
    .await?;
    let (s2, b2) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-23", f.a1_id),
    )
    .await?;
    assert_eq!(s2, StatusCode::OK);
    assert_eq!(b2["free"], json!([range_json("23", "07:00", "23:00")?]));
    Ok(())
}

#[tokio::test]
async fn expired_pending_booking_does_not_hold_time_while_deadline_at_now_does()
-> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    let now = f.clock.now();
    insert_booking(
        &f,
        f.a1_id,
        "21",
        "14:00",
        "15:00",
        "PENDING",
        Some(now - time::Duration::milliseconds(1)),
    )
    .await?;
    insert_booking(&f, f.a1_id, "21", "16:00", "17:00", "PENDING", Some(now)).await?;

    let (status, body) = get_json(
        &f.app,
        &format!("/api/courts/{}/availability?date=2026-11-21", f.a1_id),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["free"],
        json!([
            range_json("21", "06:00", "16:00")?,
            range_json("21", "17:00", "23:00")?
        ])
    );
    Ok(())
}

#[tokio::test]
async fn availability_error_precedence_checks_court_before_date() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;
    let missing_id = Uuid::parse_str(MISSING)?;
    let missing_err = get_availability(&f.pool, f.clock.as_ref(), missing_id, "not-a-date")
        .await
        .err()
        .ok_or("expected 404")?;
    assert_eq!(missing_err.status(), StatusCode::NOT_FOUND);

    let bad_date_err = get_availability(&f.pool, f.clock.as_ref(), f.a1_id, "not-a-date")
        .await
        .err()
        .ok_or("expected 400")?;
    assert_eq!(bad_date_err.status(), StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn ac_search_venues_escapes_ilike_wildcards() -> Result<(), Box<dyn Error>> {
    let _guard = DB_LOCK.lock().await;
    let f = setup().await?;

    let names = [
        ("Sân 100%", "Court A"),
        ("Sân 1000", "Court B"),
        ("Sân A_B", "Court C"),
        ("Sân AXB", "Court D"),
        ("Sân A\\B", "Court E"),
        ("Sân AB", "Court F"),
        ("Venue X", "Cầu 50%"),
        ("Venue Y", "Cầu 500"),
    ];
    for (idx, (venue_name, court_name)) in names.into_iter().enumerate() {
        let vid = Uuid::now_v7();
        let cid = Uuid::now_v7();
        sqlx::query(
            r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt")
               VALUES ($1::text::uuid, $2::text::uuid, $3, 'Addr', $4, 360, 1380)"#,
        )
        .bind(vid.to_string())
        .bind(f.binh_id.to_string())
        .bind(venue_name)
        .bind(format!("091234500{idx}"))
        .execute(&f.pool)
        .await?;
        sqlx::query(
            r#"INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak")
               VALUES ($1::text::uuid, $2::text::uuid, $3, 'BADMINTON'::"Sport", 80000, 120000)"#,
        )
        .bind(cid.to_string())
        .bind(vid.to_string())
        .bind(court_name)
        .execute(&f.pool)
        .await?;
    }

    let pct = search_venues(&f.pool, None, Some("100%"))
        .await
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        pct.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(),
        vec!["Sân 100%"]
    );

    let under = search_venues(&f.pool, None, Some("A_B"))
        .await
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        under.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(),
        vec!["Sân A_B"]
    );

    let slash = search_venues(&f.pool, None, Some("A\\B"))
        .await
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        slash.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(),
        vec!["Sân A\\B"]
    );

    let court_pct = search_venues(&f.pool, None, Some("50%"))
        .await
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        court_pct
            .iter()
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Venue X"]
    );

    Ok(())
}
