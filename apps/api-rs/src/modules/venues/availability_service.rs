use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::availability::{Availability, BusyRange, free_ranges};
use crate::shared::booking_time::{DAY_MS, MINUTE_MS, from_unix_ms, start_of_day_vn, to_unix_ms};
use crate::shared::messages::{MSG_COURT_NOT_FOUND, MSG_INVALID};

pub const BUSY_BOOKINGS_SQL: &str = r#"SELECT "startAt", "endAt" FROM "Booking" WHERE "courtId" = $1 AND "startAt" >= $2 AND "startAt" < $3 AND "endAt" > $4 AND (status = 'CONFIRMED' OR (status = 'PENDING' AND "confirmDeadline" >= $5))"#;

#[derive(sqlx::FromRow)]
struct CourtHoursRow {
    id: Uuid,
    #[sqlx(rename = "opensAt")]
    opens_at: i32,
    #[sqlx(rename = "closesAt")]
    closes_at: i32,
}

#[derive(sqlx::FromRow)]
struct BookingIntervalRow {
    #[sqlx(rename = "startAt")]
    start_at: OffsetDateTime,
    #[sqlx(rename = "endAt")]
    end_at: OffsetDateTime,
}

pub async fn get_availability(
    pool: &PgPool,
    clock: &dyn Clock,
    court_id: Uuid,
    date: &str,
) -> Result<Availability, AppError> {
    let court: Option<CourtHoursRow> = sqlx::query_as(
        r#"SELECT c.id, v."opensAt", v."closesAt" FROM "Court" c JOIN "Venue" v ON v.id = c."venueId" WHERE c.id = $1"#,
    )
    .bind(court_id)
    .fetch_optional(pool)
    .await?;

    let court = court.ok_or_else(|| AppError::not_found(MSG_COURT_NOT_FOUND))?;
    let now = clock.now();
    let day_start = start_of_day_vn(date).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let day_start_ms = to_unix_ms(day_start);
    let close_ms = day_start_ms + i128::from(court.closes_at) * MINUTE_MS;

    if close_ms <= to_unix_ms(now) {
        return Ok(Availability {
            court_id: court.id,
            date: date.to_owned(),
            opens_at: court.opens_at,
            closes_at: court.closes_at,
            free: Vec::new(),
        });
    }

    let open_ms = day_start_ms + i128::from(court.opens_at) * MINUTE_MS;
    let lower_bound =
        from_unix_ms(open_ms - DAY_MS).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let close_at = from_unix_ms(close_ms).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let open_at = from_unix_ms(open_ms).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;

    let rows: Vec<BookingIntervalRow> = sqlx::query_as(BUSY_BOOKINGS_SQL)
        .bind(court.id)
        .bind(lower_bound)
        .bind(close_at)
        .bind(open_at)
        .bind(now)
        .fetch_all(pool)
        .await?;

    let busy: Vec<BusyRange> = rows
        .into_iter()
        .map(|row| BusyRange {
            start_at: row.start_at,
            end_at: row.end_at,
        })
        .collect();

    let free = free_ranges(date, court.opens_at, court.closes_at, now, &busy)
        .ok_or_else(|| AppError::bad_request(MSG_INVALID))?;

    Ok(Availability {
        court_id: court.id,
        date: date.to_owned(),
        opens_at: court.opens_at,
        closes_at: court.closes_at,
        free,
    })
}
