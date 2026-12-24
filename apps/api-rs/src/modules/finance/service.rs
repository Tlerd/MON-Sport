use std::collections::HashMap;

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::account::js_trim;
use crate::shared::booking::{BookingSource, BookingStatus};
use crate::shared::booking_time::{
    MINUTE_MS, VN_OFFSET_MS, parse_ymd, round_fixed_4, start_of_day_vn, vn_date_string,
};
use crate::shared::convert::{db_uuid, instant_ms, iso_from_ms};
use crate::shared::finance::{FinancialChartPoint, FinancialDashboardView, FinancialQuery};
use crate::shared::messages::{MSG_FINANCE_QUERY, MSG_VENUE_NOT_FOUND};

use super::period::{HOUR_MS_I64, build_window};

const HALF_HOUR_MS_I64: i64 = 1_800_000;
const PEAK_START: i32 = 17 * 60;
const PEAK_END: i32 = 22 * 60;

#[derive(FromRow)]
struct VenueMetaRow {
    #[sqlx(rename = "ownerId")]
    owner_id: String,
    name: String,
    #[sqlx(rename = "opensAt")]
    opens_at: i32,
    #[sqlx(rename = "closesAt")]
    closes_at: i32,
    #[sqlx(rename = "courtCount")]
    court_count: i64,
}

#[derive(FromRow)]
struct BookingRow {
    #[sqlx(rename = "startMs")]
    start_ms: i64,
    #[sqlx(rename = "endMs")]
    end_ms: i64,
    status: BookingStatus,
    source: BookingSource,
    #[sqlx(rename = "customerPhone")]
    customer_phone: Option<String>,
    #[sqlx(rename = "priceTotal")]
    price_total: i32,
    #[sqlx(rename = "paidAtVenue")]
    paid_at_venue: bool,
    #[sqlx(rename = "creatorPhone")]
    creator_phone: String,
}

fn rate(part: f64, total: f64) -> f64 {
    if total > 0.0 {
        round_fixed_4(part / total)
    } else {
        0.0
    }
}

pub async fn get_dashboard(
    pool: &PgPool,
    clock: &dyn Clock,
    owner_id: Uuid,
    venue_id: Uuid,
    query: &FinancialQuery,
) -> Result<FinancialDashboardView, AppError> {
    let venue: Option<VenueMetaRow> = sqlx::query_as(
        r#"SELECT v."ownerId"::text AS "ownerId", v.name, v."opensAt", v."closesAt",
                  (SELECT COUNT(*) FROM "Court" c WHERE c."venueId" = v.id)::bigint AS "courtCount"
           FROM "Venue" v
           WHERE v.id = $1::text::uuid"#,
    )
    .bind(venue_id.to_string())
    .fetch_optional(pool)
    .await?;

    let venue = venue.ok_or_else(|| AppError::not_found(MSG_VENUE_NOT_FOUND))?;
    if db_uuid(&venue.owner_id)? != owner_id {
        return Err(AppError::not_found(MSG_VENUE_NOT_FOUND));
    }

    let date_str = match &query.date {
        Some(date) => date.clone(),
        None => {
            vn_date_string(clock.now()).ok_or_else(|| AppError::bad_request(MSG_FINANCE_QUERY))?
        }
    };
    let anchor_date =
        parse_ymd(&date_str).ok_or_else(|| AppError::bad_request(MSG_FINANCE_QUERY))?;
    let anchor_midnight =
        start_of_day_vn(&date_str).ok_or_else(|| AppError::bad_request(MSG_FINANCE_QUERY))?;
    let anchor_ms = instant_ms(anchor_midnight)?;
    let window = build_window(
        query.period,
        anchor_date,
        anchor_ms,
        venue.opens_at,
        venue.closes_at,
    )?;

    let bookings: Vec<BookingRow> = sqlx::query_as(
        r#"SELECT (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint AS "startMs",
                  (EXTRACT(EPOCH FROM b."endAt") * 1000)::bigint AS "endMs",
                  b.status,
                  b.source,
                  b."customerPhone",
                  b."priceTotal",
                  b."paidAtVenue",
                  u.phone AS "creatorPhone"
           FROM "Booking" b
           JOIN "Court" c ON c.id = b."courtId"
           JOIN "User" u ON u.id = b."createdById"
           WHERE c."venueId" = $1::text::uuid
             AND b."startAt" >= to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
             AND b."startAt" <= to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)"#,
    )
    .bind(venue_id.to_string())
    .bind(window.start_ms)
    .bind(window.end_ms)
    .fetch_all(pool)
    .await?;

    let total_bookings = bookings.len() as i64;
    let confirmed: Vec<&BookingRow> = bookings
        .iter()
        .filter(|b| b.status == BookingStatus::Confirmed)
        .collect();
    let cancelled_bookings = bookings
        .iter()
        .filter(|b| b.status == BookingStatus::Cancelled)
        .count() as i64;
    let rejected_bookings = bookings
        .iter()
        .filter(|b| b.status == BookingStatus::Rejected)
        .count() as i64;

    let paid_bookings = confirmed.iter().filter(|b| b.paid_at_venue).count() as i64;
    let unpaid_bookings = confirmed.iter().filter(|b| !b.paid_at_venue).count() as i64;
    let revenue: i64 = confirmed
        .iter()
        .filter(|b| b.paid_at_venue)
        .map(|b| i64::from(b.price_total))
        .sum();

    let mut booked_hours = 0.0_f64;
    let mut peak_hours = 0.0_f64;
    let mut normal_hours = 0.0_f64;
    let mut phone_counts: HashMap<&str, usize> = HashMap::new();

    for b in &confirmed {
        booked_hours += (b.end_ms - b.start_ms) as f64 / HOUR_MS_I64 as f64;
        let mut t = b.start_ms;
        while t < b.end_ms {
            let vn_min = (i128::from(t) + VN_OFFSET_MS).div_euclid(MINUTE_MS);
            let minute = vn_min.rem_euclid(24 * 60) as i32;
            if (PEAK_START..PEAK_END).contains(&minute) {
                peak_hours += 0.5;
            } else {
                normal_hours += 0.5;
            }
            t += HALF_HOUR_MS_I64;
        }
        let phone = match b.source {
            BookingSource::Phone => b.customer_phone.as_deref(),
            BookingSource::App => Some(b.creator_phone.as_str()),
        };
        if let Some(phone) = phone.filter(|p| !js_trim(p).is_empty()) {
            *phone_counts.entry(phone).or_insert(0) += 1;
        }
    }

    let daily_open_hours = (f64::from(venue.closes_at - venue.opens_at) / 60.0).max(0.0);
    let opening_hours = (venue.court_count as f64) * daily_open_hours * (window.total_days as f64);
    let total_customers = phone_counts.len() as i64;
    let returning_customers = phone_counts.values().filter(|&&count| count >= 2).count() as i64;

    let chart_data = window
        .slots
        .iter()
        .map(|slot| {
            let mut slot_revenue = 0_i64;
            let mut slot_hours = 0.0_f64;
            let mut slot_count = 0_i64;
            for b in &confirmed {
                if b.start_ms >= slot.start_ms && b.start_ms < slot.end_ms {
                    if b.paid_at_venue {
                        slot_revenue += i64::from(b.price_total);
                    }
                    slot_hours += (b.end_ms - b.start_ms) as f64 / HOUR_MS_I64 as f64;
                    slot_count += 1;
                }
            }
            FinancialChartPoint {
                label: slot.label.clone(),
                revenue: slot_revenue,
                booked_hours: slot_hours,
                booking_count: slot_count,
            }
        })
        .collect();

    Ok(FinancialDashboardView {
        venue_id,
        venue_name: venue.name,
        period: query.period,
        date: date_str,
        start_date: iso_from_ms(window.start_ms)?,
        end_date: iso_from_ms(window.end_ms)?,
        revenue,
        total_bookings,
        paid_bookings,
        unpaid_bookings,
        booked_hours,
        opening_hours,
        occupancy_rate: rate(booked_hours, opening_hours),
        peak_hours,
        normal_hours,
        cancelled_bookings,
        rejected_bookings,
        cancellation_rate: rate(cancelled_bookings as f64, total_bookings as f64),
        rejection_rate: rate(rejected_bookings as f64, total_bookings as f64),
        total_customers,
        returning_customers,
        chart_data,
    })
}
