mod common;

use axum::http::StatusCode;
use common::{DB_LOCK, Harness, MISSING, Reply, TestResult, at, message};
use serde_json::json;
use uuid::Uuid;

struct World {
    h: Harness,
    admin: Uuid,
    binh: Uuid,
    dung: Uuid,
    an: Uuid,
    chi: Uuid,
    staff: Uuid,
    va: Uuid,
    a1: Uuid,
    a2: Uuid,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at("2026-11-20T10:00:00+07:00")?).await?;
    let admin = h.user("Quản trị", "0900000000", "ADMIN", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let dung = h.user("Dũng", "0912345679", "OWNER", None).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let chi = h.user("Chi", "0901234568", "USER", None).await?;
    let va = h.venue(binh, "Cầu lông A", "0912345678", 360, 1380).await?;
    h.venue(dung, "Cầu lông B", "0912345679", 480, 1320).await?;
    let staff = h.user("Nhân viên", "0901234569", "STAFF", Some(va)).await?;
    let a1 = h.court(va, "Sân 1", 80_000, 120_000).await?;
    let a2 = h.court(va, "Sân 2", 80_000, 120_000).await?;
    Ok(World {
        h,
        admin,
        binh,
        dung,
        an,
        chi,
        staff,
        va,
        a1,
        a2,
    })
}

struct SeedBooking<'a> {
    court: Uuid,
    who: Uuid,
    start: &'a str,
    end: &'a str,
    status: &'a str,
    price: i32,
    paid: bool,
    source: &'a str,
    customer_phone: Option<&'a str>,
}

async fn seed_booking(w: &World, b: SeedBooking<'_>) -> TestResult<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "customerPhone", "priceTotal", "paidAtVenue")
           VALUES ($1::text::uuid, $2::text::uuid, $3::timestamptz, $4::timestamptz,
                   $5::"BookingStatus", $6::"BookingSource", $7::text::uuid, $8, $9, $10)"#,
    )
    .bind(id.to_string())
    .bind(b.court.to_string())
    .bind(b.start)
    .bind(b.end)
    .bind(b.status)
    .bind(b.source)
    .bind(b.who.to_string())
    .bind(b.customer_phone)
    .bind(b.price)
    .bind(b.paid)
    .execute(&w.h.pool)
    .await?;
    Ok(id)
}

async fn financials(w: &World, who: Option<Uuid>, venue: &str, query: &str) -> TestResult<Reply> {
    let suffix = if query.is_empty() {
        String::new()
    } else {
        format!("?{query}")
    };
    w.h.call(
        "GET",
        &format!("/api/owner/venues/{venue}/financials{suffix}"),
        who,
        None,
    )
    .await
}

#[tokio::test]
async fn ac_1_week_revenue_paid_unpaid_and_booked_hours() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for i in 0..8 {
        seed_booking(
            &w,
            SeedBooking {
                court: w.a1,
                who: w.an,
                start: &format!("2026-11-16T{:02}:00:00+07:00", 10 + i),
                end: &format!("2026-11-16T{:02}:00:00+07:00", 11 + i),
                status: "CONFIRMED",
                price: 120_000,
                paid: true,
                source: "APP",
                customer_phone: None,
            },
        )
        .await?;
    }
    for i in 0..2 {
        seed_booking(
            &w,
            SeedBooking {
                court: w.a2,
                who: w.chi,
                start: &format!("2026-11-17T{:02}:00:00+07:00", 10 + i),
                end: &format!("2026-11-17T{:02}:00:00+07:00", 11 + i),
                status: "CONFIRMED",
                price: 120_000,
                paid: false,
                source: "APP",
                customer_phone: None,
            },
        )
        .await?;
    }

    let res = financials(
        &w,
        Some(w.binh),
        &w.va.to_string(),
        "period=week&date=2026-11-20",
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["revenue"], 960_000);
    assert_eq!(res.body["totalBookings"], 10);
    assert_eq!(res.body["paidBookings"], 8);
    assert_eq!(res.body["unpaidBookings"], 2);
    assert_eq!(res.body["bookedHours"], json!(10));
    assert_eq!(res.body["chartData"][0]["label"], "T2 16/11");
    assert_eq!(res.body["chartData"][0]["revenue"], 960_000);
    assert_eq!(res.body["chartData"][0]["bookedHours"], json!(8));
    assert_eq!(res.body["chartData"][0]["bookingCount"], 8);
    assert_eq!(res.body["chartData"][1]["label"], "T3 17/11");
    assert_eq!(res.body["chartData"][1]["revenue"], 0);
    assert_eq!(res.body["chartData"][1]["bookingCount"], 2);
    Ok(())
}

#[tokio::test]
async fn ac_2_occupancy_rate_confirmed_hours_over_opening_hours() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    seed_booking(
        &w,
        SeedBooking {
            court: w.a1,
            who: w.an,
            start: "2026-11-20T10:00:00+07:00",
            end: "2026-11-20T11:00:00+07:00",
            status: "CONFIRMED",
            price: 80_000,
            paid: false,
            source: "APP",
            customer_phone: None,
        },
    )
    .await?;
    seed_booking(
        &w,
        SeedBooking {
            court: w.a2,
            who: w.chi,
            start: "2026-11-20T14:00:00+07:00",
            end: "2026-11-20T15:00:00+07:00",
            status: "CONFIRMED",
            price: 80_000,
            paid: false,
            source: "APP",
            customer_phone: None,
        },
    )
    .await?;

    let res = financials(
        &w,
        Some(w.binh),
        &w.va.to_string(),
        "period=day&date=2026-11-20",
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["bookedHours"], json!(2));
    assert_eq!(res.body["openingHours"], json!(34));
    assert_eq!(res.body["occupancyRate"], json!(0.0588));
    Ok(())
}

#[tokio::test]
async fn ac_3_peak_and_normal_hours_in_30m_blocks() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for (court, who, start, end) in [
        (
            w.a1,
            w.an,
            "2026-11-20T15:00:00+07:00",
            "2026-11-20T16:00:00+07:00",
        ),
        (
            w.a1,
            w.chi,
            "2026-11-20T18:00:00+07:00",
            "2026-11-20T19:00:00+07:00",
        ),
        (
            w.a2,
            w.an,
            "2026-11-20T16:30:00+07:00",
            "2026-11-20T17:30:00+07:00",
        ),
    ] {
        seed_booking(
            &w,
            SeedBooking {
                court,
                who,
                start,
                end,
                status: "CONFIRMED",
                price: 100_000,
                paid: false,
                source: "APP",
                customer_phone: None,
            },
        )
        .await?;
    }

    let res = financials(
        &w,
        Some(w.binh),
        &w.va.to_string(),
        "period=day&date=2026-11-20",
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["normalHours"], json!(1.5));
    assert_eq!(res.body["peakHours"], json!(1.5));
    Ok(())
}

#[tokio::test]
async fn ac_4_cancellation_and_rejection_rates() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for i in 0..6 {
        seed_booking(
            &w,
            SeedBooking {
                court: w.a1,
                who: w.an,
                start: &format!("2026-11-20T{:02}:00:00+07:00", 10 + i),
                end: &format!("2026-11-20T{:02}:00:00+07:00", 11 + i),
                status: "CONFIRMED",
                price: 120_000,
                paid: false,
                source: "APP",
                customer_phone: None,
            },
        )
        .await?;
    }
    for (court, start, end, status) in [
        (
            w.a1,
            "2026-11-20T16:00:00+07:00",
            "2026-11-20T17:00:00+07:00",
            "CANCELLED",
        ),
        (
            w.a1,
            "2026-11-20T17:00:00+07:00",
            "2026-11-20T18:00:00+07:00",
            "CANCELLED",
        ),
        (
            w.a2,
            "2026-11-20T18:00:00+07:00",
            "2026-11-20T19:00:00+07:00",
            "REJECTED",
        ),
        (
            w.a2,
            "2026-11-20T19:00:00+07:00",
            "2026-11-20T20:00:00+07:00",
            "REJECTED",
        ),
    ] {
        seed_booking(
            &w,
            SeedBooking {
                court,
                who: w.chi,
                start,
                end,
                status,
                price: 120_000,
                paid: false,
                source: "APP",
                customer_phone: None,
            },
        )
        .await?;
    }

    let res = financials(
        &w,
        Some(w.binh),
        &w.va.to_string(),
        "period=week&date=2026-11-20",
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["totalBookings"], 10);
    assert_eq!(res.body["cancelledBookings"], 2);
    assert_eq!(res.body["rejectedBookings"], 2);
    assert_eq!(res.body["cancellationRate"], json!(0.2));
    assert_eq!(res.body["rejectionRate"], json!(0.2));
    Ok(())
}

#[tokio::test]
async fn ac_5_returning_customers_by_phone_and_ignores_null_phone() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for (court, who, day, hour, source, phone) in [
        (w.a1, w.an, "2026-11-05", 10, "APP", None),
        (w.a1, w.an, "2026-11-10", 11, "APP", None),
        (w.a1, w.an, "2026-11-15", 12, "APP", None),
        (w.a2, w.chi, "2026-11-20", 14, "APP", None),
        (w.a2, w.binh, "2026-11-25", 16, "PHONE", None),
        (w.a2, w.binh, "2026-11-26", 16, "PHONE", Some("   ")),
    ] {
        seed_booking(
            &w,
            SeedBooking {
                court,
                who,
                start: &format!("{day}T{hour:02}:00:00+07:00"),
                end: &format!("{day}T{:02}:00:00+07:00", hour + 1),
                status: "CONFIRMED",
                price: 100_000,
                paid: false,
                source,
                customer_phone: phone,
            },
        )
        .await?;
    }

    let res = financials(
        &w,
        Some(w.binh),
        &w.va.to_string(),
        "period=month&date=2026-11-20",
    )
    .await?;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["totalCustomers"], 2);
    assert_eq!(res.body["returningCustomers"], 1);
    assert_eq!(res.body["chartData"].as_array().map(Vec::len), Some(30));
    assert_eq!(res.body["chartData"][0]["label"], "01/11");
    assert_eq!(res.body["chartData"][29]["label"], "30/11");
    Ok(())
}

#[tokio::test]
async fn ac_6_empty_period_returns_zeros_and_zero_chart_points() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let week = financials(
        &w,
        Some(w.binh),
        &w.va.to_string(),
        "period=week&date=2026-11-20",
    )
    .await?;
    assert_eq!(week.status, StatusCode::OK);
    assert_eq!(week.body["revenue"], 0);
    assert_eq!(week.body["bookedHours"], json!(0));
    assert_eq!(week.body["occupancyRate"], json!(0));
    assert_eq!(week.body["totalBookings"], 0);
    assert_eq!(week.body["cancellationRate"], json!(0));
    assert_eq!(week.body["rejectionRate"], json!(0));
    assert_eq!(week.body["totalCustomers"], 0);
    assert_eq!(week.body["returningCustomers"], 0);
    assert_eq!(week.body["chartData"].as_array().map(Vec::len), Some(7));
    for point in week.body["chartData"].as_array().ok_or("chartData")? {
        assert_eq!(point["revenue"], 0);
        assert_eq!(point["bookedHours"], json!(0));
        assert_eq!(point["bookingCount"], 0);
    }

    let day = financials(
        &w,
        Some(w.binh),
        &w.va.to_string(),
        "period=day&date=2026-11-20",
    )
    .await?;
    assert_eq!(day.status, StatusCode::OK);
    assert_eq!(day.body["chartData"].as_array().map(Vec::len), Some(17));
    assert_eq!(day.body["chartData"][0]["label"], "06:00");
    assert_eq!(day.body["chartData"][16]["label"], "22:00");
    Ok(())
}

#[tokio::test]
async fn ac_7_owner_isolation_404_guest_401_non_owner_403_and_bad_params_400() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let other = financials(&w, Some(w.dung), &w.va.to_string(), "").await?;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    assert_eq!(message(&other), "Không tìm thấy đơn vị");
    assert_eq!(
        financials(&w, Some(w.binh), MISSING, "").await?.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        financials(&w, None, &w.va.to_string(), "").await?.status,
        StatusCode::UNAUTHORIZED
    );
    for who in [w.an, w.staff, w.admin] {
        assert_eq!(
            financials(&w, Some(who), &w.va.to_string(), "")
                .await?
                .status,
            StatusCode::FORBIDDEN
        );
    }
    let bad_id = financials(&w, Some(w.binh), "abc", "period=year").await?;
    assert_eq!(bad_id.status, StatusCode::BAD_REQUEST);
    assert_eq!(message(&bad_id), "Dữ liệu không hợp lệ");

    for query in [
        "period=year",
        "date=2026-13-45",
        "date=abc",
        "period=day&period=week",
    ] {
        let bad_q = financials(&w, Some(w.binh), &w.va.to_string(), query).await?;
        assert_eq!(bad_q.status, StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(message(&bad_q), "Tham số truy vấn tài chính không hợp lệ");
    }

    w.h.clock.set(at("2026-11-22T17:30:00Z")?);
    let default_date = financials(&w, Some(w.binh), &w.va.to_string(), "").await?;
    assert_eq!(default_date.status, StatusCode::OK);
    assert_eq!(default_date.body["period"], "week");
    assert_eq!(default_date.body["date"], "2026-11-23");
    Ok(())
}
