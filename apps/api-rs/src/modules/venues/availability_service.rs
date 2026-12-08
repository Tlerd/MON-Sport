use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::availability::{Availability, BusyRange, free_ranges};
use crate::shared::booking_time::{MINUTE_MS, from_unix_ms, start_of_day_vn, to_unix_ms};
use crate::shared::messages::{MSG_COURT_NOT_FOUND, MSG_INVALID};

pub const AVAILABILITY_SQL: &str = r#"SELECT c.id::text, v."opensAt", v."closesAt", b."startAt", b."endAt" FROM "Court" c JOIN "Venue" v ON v.id = c."venueId" LEFT JOIN LATERAL (SELECT (EXTRACT(EPOCH FROM bk."startAt") * 1000)::bigint AS "startAt", (EXTRACT(EPOCH FROM bk."endAt") * 1000)::bigint AS "endAt" FROM "Booking" bk WHERE bk."courtId" = c.id AND ($2::bigint + v."closesAt"::bigint * 60000) > $3::bigint AND bk."startAt" >= to_timestamp(($2::bigint + v."opensAt"::bigint * 60000 - 86400000)::double precision / 1000)::timestamptz(3) AND bk."startAt" < to_timestamp(($2::bigint + v."closesAt"::bigint * 60000)::double precision / 1000)::timestamptz(3) AND bk."endAt" > to_timestamp(($2::bigint + v."opensAt"::bigint * 60000)::double precision / 1000)::timestamptz(3) AND (bk.status = 'CONFIRMED' OR (bk.status = 'PENDING' AND bk."confirmDeadline" >= to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)))) b ON true WHERE c.id = $1::text::uuid"#;

#[derive(sqlx::FromRow)]
struct AvailabilityRow {
    id: String,
    #[sqlx(rename = "opensAt")]
    opens_at: i32,
    #[sqlx(rename = "closesAt")]
    closes_at: i32,
    #[sqlx(rename = "startAt")]
    start_at: Option<i64>,
    #[sqlx(rename = "endAt")]
    end_at: Option<i64>,
}

fn parse_uuid(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|err| AppError::Db(sqlx::Error::Decode(Box::new(err))))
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
    let now_ms = to_unix_ms(clock.now());
    let day_start = start_of_day_vn(date);
    let day_start_ms_opt = day_start.and_then(|dt| i64::try_from(to_unix_ms(dt)).ok());
    let now_ms_opt = i64::try_from(now_ms).ok();

    let rows: Vec<AvailabilityRow> = sqlx::query_as(AVAILABILITY_SQL)
        .bind(court_id.to_string())
        .bind(day_start_ms_opt)
        .bind(now_ms_opt)
        .fetch_all(pool)
        .await?;

    let Some(first) = rows.first() else {
        return Err(AppError::not_found(MSG_COURT_NOT_FOUND));
    };
    let court_id = parse_uuid(&first.id)?;
    let opens_at = first.opens_at;
    let closes_at = first.closes_at;

    let now = from_unix_ms(now_ms).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let day_start = day_start.ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let day_start_ms = to_unix_ms(day_start);
    let close_ms = day_start_ms + i128::from(closes_at) * MINUTE_MS;

    if close_ms <= now_ms {
        return Ok(Availability {
            court_id,
            date: date.to_owned(),
            opens_at,
            closes_at,
            free: Vec::new(),
        });
    }

    let mut busy = Vec::with_capacity(rows.len());
    for row in rows {
        if let (Some(start_at), Some(end_at)) = (row.start_at, row.end_at) {
            busy.push(BusyRange {
                start_at: ms_to_offset(start_at)?,
                end_at: ms_to_offset(end_at)?,
            });
        }
    }

    let free = free_ranges(date, opens_at, closes_at, now, &busy)
        .ok_or_else(|| AppError::bad_request(MSG_INVALID))?;

    Ok(Availability {
        court_id,
        date: date.to_owned(),
        opens_at,
        closes_at,
        free,
    })
}
