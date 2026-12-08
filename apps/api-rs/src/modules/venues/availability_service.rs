use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::availability::{Availability, BusyRange, free_ranges};
use crate::shared::booking_time::{DAY_MS, MINUTE_MS, from_unix_ms, start_of_day_vn, to_unix_ms};
use crate::shared::messages::{MSG_COURT_NOT_FOUND, MSG_INVALID};

pub const BUSY_BOOKINGS_SQL: &str = r#"SELECT (EXTRACT(EPOCH FROM "startAt") * 1000)::bigint AS "startAt", (EXTRACT(EPOCH FROM "endAt") * 1000)::bigint AS "endAt" FROM "Booking" WHERE "courtId" = $1::text::uuid AND "startAt" >= to_timestamp($2::bigint::double precision / 1000)::timestamptz(3) AND "startAt" < to_timestamp($3::bigint::double precision / 1000)::timestamptz(3) AND "endAt" > to_timestamp($4::bigint::double precision / 1000)::timestamptz(3) AND (status = 'CONFIRMED' OR (status = 'PENDING' AND "confirmDeadline" >= to_timestamp($5::bigint::double precision / 1000)::timestamptz(3)))"#;

#[derive(sqlx::FromRow)]
struct CourtHoursRow {
    id: String,
    #[sqlx(rename = "opensAt")]
    opens_at: i32,
    #[sqlx(rename = "closesAt")]
    closes_at: i32,
}

#[derive(sqlx::FromRow)]
struct BookingIntervalRow {
    #[sqlx(rename = "startAt")]
    start_at: i64,
    #[sqlx(rename = "endAt")]
    end_at: i64,
}

fn parse_uuid(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|err| AppError::Db(sqlx::Error::Decode(Box::new(err))))
}

fn ms_to_i64(ms: i128) -> Result<i64, AppError> {
    i64::try_from(ms).map_err(|_| AppError::bad_request(MSG_INVALID))
}

fn ms_to_offset(ms: i64) -> Result<OffsetDateTime, AppError> {
    from_unix_ms(i128::from(ms))
        .ok_or_else(|| AppError::Db(sqlx::Error::Decode("timestamp out of range".into())))
}

pub async fn get_availability(
    pool: &PgPool,
    clock: &dyn Clock,
    court_id: Uuid,
    date: &str,
) -> Result<Availability, AppError> {
    let court: Option<CourtHoursRow> = sqlx::query_as(
        r#"SELECT c.id::text, v."opensAt", v."closesAt" FROM "Court" c JOIN "Venue" v ON v.id = c."venueId" WHERE c.id = $1::text::uuid"#,
    )
    .bind(court_id.to_string())
    .fetch_optional(pool)
    .await?;

    let court = court.ok_or_else(|| AppError::not_found(MSG_COURT_NOT_FOUND))?;
    let court_id = parse_uuid(&court.id)?;
    let now_ms = to_unix_ms(clock.now());
    let now = from_unix_ms(now_ms).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let day_start = start_of_day_vn(date).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let day_start_ms = to_unix_ms(day_start);
    let close_ms = day_start_ms + i128::from(court.closes_at) * MINUTE_MS;

    if close_ms <= now_ms {
        return Ok(Availability {
            court_id,
            date: date.to_owned(),
            opens_at: court.opens_at,
            closes_at: court.closes_at,
            free: Vec::new(),
        });
    }

    let open_ms = day_start_ms + i128::from(court.opens_at) * MINUTE_MS;
    let lower_bound_ms = ms_to_i64(open_ms - DAY_MS)?;
    let close_ms_i64 = ms_to_i64(close_ms)?;
    let open_ms_i64 = ms_to_i64(open_ms)?;
    let now_ms_i64 = ms_to_i64(now_ms)?;

    let rows: Vec<BookingIntervalRow> = sqlx::query_as(BUSY_BOOKINGS_SQL)
        .bind(court_id.to_string())
        .bind(lower_bound_ms)
        .bind(close_ms_i64)
        .bind(open_ms_i64)
        .bind(now_ms_i64)
        .fetch_all(pool)
        .await?;

    let mut busy = Vec::with_capacity(rows.len());
    for row in rows {
        busy.push(BusyRange {
            start_at: ms_to_offset(row.start_at)?,
            end_at: ms_to_offset(row.end_at)?,
        });
    }

    let free = free_ranges(date, court.opens_at, court.closes_at, now, &busy)
        .ok_or_else(|| AppError::bad_request(MSG_INVALID))?;

    Ok(Availability {
        court_id,
        date: date.to_owned(),
        opens_at: court.opens_at,
        closes_at: court.closes_at,
        free,
    })
}
