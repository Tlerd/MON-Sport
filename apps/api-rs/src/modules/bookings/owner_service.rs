use sqlx::FromRow;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::retry_on_deadlock;
use crate::modules::venues::owner_service::VenueScope;
use crate::shared::booking::{BookingSource, BookingStatus};
use crate::shared::booking_input::PhoneBookingRequest;
use crate::shared::booking_time::booking_price;
use crate::shared::booking_views::OwnerBookingView;
use crate::shared::convert::instant_ms;
use crate::shared::messages::{MSG_BUSY, MSG_START_PASSED};

use super::rows::{BOOKING_COLUMNS, BookingRow};
use super::store::{
    ExpireBy, NewBooking, assert_open, assert_scope, assert_slot, expire_bookings, find_court,
    insert_booking, lock_court, lock_venue_of, taken_on_overlap,
};

pub struct OwnerEntry<'a> {
    pub scope: VenueScope,
    pub creator: Uuid,
    pub request: &'a PhoneBookingRequest,
    pub now_ms: i64,
}

pub async fn checked_entry<'a>(
    state: &AppState,
    scope: VenueScope,
    creator: Uuid,
    request: &'a PhoneBookingRequest,
) -> Result<OwnerEntry<'a>, AppError> {
    let now = state.clock.now();
    let slot = &request.slot;
    assert_slot(slot.start_at, slot.end_at)?;
    let court = find_court(&mut *state.db.acquire().await?, &slot.court_id.to_string()).await?;
    assert_scope(&court, scope)?;
    assert_open(&court, slot.start_at, slot.end_at)?;
    if slot.start_at <= now {
        return Err(AppError::bad_request(MSG_START_PASSED));
    }
    Ok(OwnerEntry {
        scope,
        creator,
        request,
        now_ms: instant_ms(now)?,
    })
}

async fn insert_once(
    state: &AppState,
    entry: &OwnerEntry<'_>,
) -> Result<OwnerBookingView, AppError> {
    let slot = &entry.request.slot;
    let court_id = slot.court_id.to_string();
    let mut tx = state.db.begin().await?;
    lock_venue_of(&mut tx, &court_id, Some(entry.scope)).await?;
    lock_court(&mut tx, &court_id).await?;
    let court = find_court(&mut tx, &court_id).await?;
    assert_scope(&court, entry.scope)?;
    assert_open(&court, slot.start_at, slot.end_at)?;
    expire_bookings(&mut tx, ExpireBy::Court, &court.id, entry.now_ms).await?;
    let created = insert_booking(
        &mut tx,
        &NewBooking {
            court: &court,
            series_id: None,
            start_ms: instant_ms(slot.start_at)?,
            end_ms: instant_ms(slot.end_at)?,
            status: BookingStatus::Confirmed,
            source: BookingSource::Phone,
            created_by: entry.creator,
            customer_name: entry.request.customer_name.as_deref(),
            customer_phone: entry.request.customer_phone.as_deref(),
            price_total: booking_price(
                slot.start_at,
                slot.end_at,
                court.price_normal,
                court.price_peak,
            ),
            deadline_ms: None,
            confirmed_ms: Some(entry.now_ms),
            created_ms: entry.now_ms,
        },
    )
    .await?;
    let view = created.owner_view(None)?;
    tx.commit().await?;
    Ok(view)
}

pub async fn enter_phone_booking(
    state: &AppState,
    scope: VenueScope,
    creator: Uuid,
    request: &PhoneBookingRequest,
) -> Result<OwnerBookingView, AppError> {
    let entry = checked_entry(state, scope, creator, request).await?;
    retry_on_deadlock(
        || async { insert_once(state, &entry).await.map_err(taken_on_overlap) },
        Some(MSG_BUSY),
    )
    .await
}

#[derive(FromRow)]
struct ListRow {
    #[sqlx(flatten)]
    booking: BookingRow,
    #[sqlx(rename = "creatorName")]
    creator_name: String,
    #[sqlx(rename = "creatorPhone")]
    creator_phone: Option<String>,
}

async fn expire_scope(state: &AppState, by: ExpireBy, id: &str) -> Result<(), AppError> {
    let now_ms = instant_ms(state.clock.now())?;
    expire_bookings(&mut *state.db.acquire().await?, by, id, now_ms).await?;
    Ok(())
}

pub async fn for_owner(
    state: &AppState,
    scope: VenueScope,
    status: BookingStatus,
) -> Result<Vec<OwnerBookingView>, AppError> {
    let (by, id, filter) = match scope {
        VenueScope::Venue(id) => (ExpireBy::Venue, id, r#"c."venueId""#),
        VenueScope::Owner(id) => (ExpireBy::Owner, id, r#"v."ownerId""#),
    };
    let id = id.to_string();
    retry_on_deadlock(|| expire_scope(state, by, &id), Some(MSG_BUSY)).await?;
    let sql = format!(
        r#"SELECT {BOOKING_COLUMNS}, u.name AS "creatorName", u.phone AS "creatorPhone"
           FROM "Booking" b
           JOIN "Court" c ON c.id = b."courtId"
           JOIN "Venue" v ON v.id = c."venueId"
           JOIN "User" u ON u.id = b."createdById"
           WHERE b.status = $1::text::"BookingStatus" AND {filter} = $2::text::uuid
             AND b."endAt" <= '9999-12-31 23:59:59.999+00'
           ORDER BY b."startAt" ASC"#
    );
    let rows: Vec<ListRow> = sqlx::query_as(&sql)
        .bind(status.as_str())
        .bind(&id)
        .fetch_all(&state.db)
        .await?;
    rows.into_iter()
        .map(|row| {
            row.booking
                .owner_view(Some((row.creator_name, row.creator_phone)))
        })
        .collect()
}
