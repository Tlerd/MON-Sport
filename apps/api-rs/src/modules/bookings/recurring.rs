use sqlx::PgConnection;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::retry_on_deadlock;
use crate::modules::venues::owner_service::VenueScope;
use crate::shared::booking::{BookingSource, BookingStatus};
use crate::shared::booking_input::RecurringRequest;
use crate::shared::booking_time::{DAY_MS, booking_price, from_unix_ms};
use crate::shared::booking_views::{OwnerBookingView, RecurringPhoneBookingResponse, SkippedSlot};
use crate::shared::convert::{instant_ms, iso_from_ms};
use crate::shared::messages::{MSG_ALL_WEEKS_TAKEN, MSG_BUSY, MSG_INVALID};

use super::owner_service::{OwnerEntry, checked_entry};
use super::store::{
    CourtInfo, ExpireBy, NewBooking, assert_open, assert_scope, expire_bookings, find_court,
    insert_booking, lock_court, lock_venue_of, taken_on_overlap,
};

const WEEK_DAYS: i64 = 7;

type Week = (i64, i64);

async fn busy_between(
    conn: &mut PgConnection,
    court_id: &str,
    from_ms: i64,
    to_ms: i64,
) -> Result<Vec<(i64, i64)>, AppError> {
    let day_ms = i64::try_from(DAY_MS).map_err(|_| AppError::bad_request(MSG_INVALID))?;
    Ok(sqlx::query_as(
        r#"SELECT (EXTRACT(EPOCH FROM "startAt") * 1000)::bigint, (EXTRACT(EPOCH FROM "endAt") * 1000)::bigint
           FROM "Booking"
           WHERE "courtId" = $1::text::uuid AND status IN ('PENDING', 'CONFIRMED')
             AND "startAt" >= to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
             AND "startAt" < to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)
             AND "endAt" > to_timestamp($4::bigint::double precision / 1000)::timestamptz(3)"#,
    )
    .bind(court_id)
    .bind(from_ms - day_ms)
    .bind(to_ms)
    .bind(from_ms)
    .fetch_all(conn)
    .await?)
}

async fn create_week(
    conn: &mut PgConnection,
    entry: &OwnerEntry<'_>,
    court: &CourtInfo,
    series_id: Uuid,
    (start_ms, end_ms): (i64, i64),
) -> Result<OwnerBookingView, AppError> {
    let invalid = || AppError::bad_request(MSG_INVALID);
    let start = from_unix_ms(i128::from(start_ms)).ok_or_else(invalid)?;
    let end = from_unix_ms(i128::from(end_ms)).ok_or_else(invalid)?;
    insert_booking(
        conn,
        &NewBooking {
            court,
            series_id: Some(series_id),
            start_ms,
            end_ms,
            status: BookingStatus::Confirmed,
            source: BookingSource::Phone,
            created_by: entry.creator,
            customer_name: entry.request.customer_name.as_deref(),
            customer_phone: entry.request.customer_phone.as_deref(),
            price_total: booking_price(start, end, court.price_normal, court.price_peak),
            deadline_ms: None,
            confirmed_ms: Some(entry.now_ms),
            created_ms: entry.now_ms,
        },
    )
    .await?
    .owner_view(None)
}

async fn recurring_once(
    state: &AppState,
    entry: &OwnerEntry<'_>,
    occurrences: &[(i64, i64)],
) -> Result<RecurringPhoneBookingResponse, AppError> {
    let slot = &entry.request.slot;
    let court_id = slot.court_id.to_string();
    let mut tx = state.db.begin().await?;
    lock_venue_of(&mut tx, &court_id, Some(entry.scope)).await?;
    lock_court(&mut tx, &court_id).await?;
    let court = find_court(&mut tx, &court_id).await?;
    assert_scope(&court, entry.scope)?;
    assert_open(&court, slot.start_at, slot.end_at)?;
    expire_bookings(&mut tx, ExpireBy::Court, &court.id, entry.now_ms).await?;
    let (first_start, last_end) = occurrences
        .first()
        .zip(occurrences.last())
        .map(|(first, last)| (first.0, last.1))
        .ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    let busy = busy_between(&mut tx, &court.id, first_start, last_end).await?;
    let (skipped, free): (Vec<Week>, Vec<Week>) = occurrences
        .iter()
        .copied()
        .partition(|&(start, end)| busy.iter().any(|&(from, to)| from < end && to > start));
    if free.is_empty() {
        return Err(AppError::conflict_nestjs(MSG_ALL_WEEKS_TAKEN));
    }
    let series_id = Uuid::new_v4();
    let mut created = Vec::with_capacity(free.len());
    for week in free {
        created.push(create_week(&mut tx, entry, &court, series_id, week).await?);
    }
    let skipped = skipped
        .into_iter()
        .map(|(start, end)| {
            Ok(SkippedSlot {
                start_at: iso_from_ms(start)?,
                end_at: iso_from_ms(end)?,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    tx.commit().await?;
    Ok(RecurringPhoneBookingResponse {
        series_id,
        created,
        skipped,
    })
}

pub async fn enter_recurring(
    state: &AppState,
    scope: VenueScope,
    creator: Uuid,
    request: &RecurringRequest,
) -> Result<RecurringPhoneBookingResponse, AppError> {
    let entry = checked_entry(state, scope, creator, &request.booking).await?;
    let slot = &request.booking.slot;
    let week_ms =
        i64::try_from(DAY_MS).map_err(|_| AppError::bad_request(MSG_INVALID))? * WEEK_DAYS;
    let start_ms = instant_ms(slot.start_at)?;
    let end_ms = instant_ms(slot.end_at)?;
    let occurrences: Vec<(i64, i64)> = (0..i64::from(request.weeks))
        .map(|k| (start_ms + k * week_ms, end_ms + k * week_ms))
        .collect();
    retry_on_deadlock(
        || async {
            recurring_once(state, &entry, &occurrences)
                .await
                .map_err(taken_on_overlap)
        },
        Some(MSG_BUSY),
    )
    .await
}
