use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::conflict_on_deadlock;
use crate::modules::notifications::service::create_notification;
use crate::modules::venues::owner_service::VenueScope;
use crate::shared::booking::BookingStatus;
use crate::shared::booking_views::{BookingView, PaidAtVenueResponse};
use crate::shared::convert::instant_ms;
use crate::shared::messages::{
    MSG_BOOKING_NOT_FOUND, MSG_BUSY, MSG_FORBIDDEN, MSG_PAID_NOT_CONFIRMED, MSG_REQUEST_EXPIRED,
    MSG_REQUEST_NOT_PENDING,
};
use crate::shared::notification::NotificationType;

use super::cancel::find_court_id;
use super::rows::{DetailRow, fetch_detail};
use super::store::{ExpireBy, cancel_match_of_booking, expire_bookings, lock_court, lock_venue_of};

#[derive(Debug, Clone, Copy)]
pub enum Decision {
    Confirmed,
    Rejected,
}

struct Ruling<'a> {
    court_id: &'a str,
    booking_id: &'a str,
    scope: VenueScope,
    decision: Decision,
    now_ms: i64,
}

fn not_found() -> AppError {
    AppError::not_found(MSG_BOOKING_NOT_FOUND)
}

async fn decide_transaction(
    state: &AppState,
    ruling: &Ruling<'_>,
) -> Result<(bool, DetailRow), AppError> {
    let id = ruling.booking_id;
    let mut tx = state.db.begin().await?;
    lock_venue_of(&mut tx, ruling.court_id, None).await?;
    lock_court(&mut tx, ruling.court_id).await?;
    let booking = fetch_detail(&mut tx, id).await?.ok_or_else(not_found)?;
    if !booking.owned_by(ruling.scope)? {
        return Err(AppError::forbidden(MSG_FORBIDDEN));
    }
    expire_bookings(&mut tx, ExpireBy::Booking, id, ruling.now_ms).await?;
    let (status, confirmed_ms, kind) = match ruling.decision {
        Decision::Confirmed => (
            BookingStatus::Confirmed,
            Some(ruling.now_ms),
            NotificationType::BookingConfirmed,
        ),
        Decision::Rejected => (
            BookingStatus::Rejected,
            None,
            NotificationType::BookingRejected,
        ),
    };
    let updated = sqlx::query(
        r#"UPDATE "Booking" SET status = $2::text::"BookingStatus",
               "confirmedAt" = COALESCE(to_timestamp($3::bigint::double precision / 1000)::timestamptz(3), "confirmedAt")
           WHERE id = $1::text::uuid AND status = 'PENDING'
             AND "confirmDeadline" >= to_timestamp($4::bigint::double precision / 1000)::timestamptz(3)"#,
    )
    .bind(id)
    .bind(status.as_str())
    .bind(confirmed_ms)
    .bind(ruling.now_ms)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        > 0;
    if updated {
        create_notification(
            &mut tx,
            state.clock.as_ref(),
            &booking.booking.created_by_id,
            kind,
            id,
            None,
        )
        .await?;
        if let Decision::Rejected = ruling.decision {
            cancel_match_of_booking(&mut tx, state.clock.as_ref(), id).await?;
        }
    }
    let after = fetch_detail(&mut tx, id).await?.ok_or_else(not_found)?;
    tx.commit().await?;
    Ok((updated, after))
}

pub async fn decide(
    state: &AppState,
    scope: VenueScope,
    booking_id: Uuid,
    decision: Decision,
) -> Result<BookingView, AppError> {
    let id = booking_id.to_string();
    let court_id = find_court_id(&state.db, &id).await?;
    let ruling = Ruling {
        court_id: &court_id,
        booking_id: &id,
        scope,
        decision,
        now_ms: instant_ms(state.clock.now())?,
    };
    let (updated, row) =
        conflict_on_deadlock(|| decide_transaction(state, &ruling), MSG_BUSY).await?;
    if !updated {
        return Err(AppError::conflict_nestjs(
            if row.booking.status == BookingStatus::Expired {
                MSG_REQUEST_EXPIRED
            } else {
                MSG_REQUEST_NOT_PENDING
            },
        ));
    }
    row.booking.view()
}

async fn paid_transaction(
    state: &AppState,
    court_id: &str,
    booking_id: &str,
    owner: VenueScope,
    paid: bool,
) -> Result<(), AppError> {
    let not_confirmed = || AppError::bad_request(MSG_PAID_NOT_CONFIRMED);
    let mut tx = state.db.begin().await?;
    lock_venue_of(&mut tx, court_id, None).await?;
    lock_court(&mut tx, court_id).await?;
    let booking = fetch_detail(&mut tx, booking_id)
        .await?
        .ok_or_else(not_found)?;
    if !booking.owned_by(owner)? {
        return Err(not_found());
    }
    if booking.booking.status != BookingStatus::Confirmed {
        return Err(not_confirmed());
    }
    let updated = sqlx::query(
        r#"UPDATE "Booking" SET "paidAtVenue" = $2 WHERE id = $1::text::uuid AND status = 'CONFIRMED'"#,
    )
    .bind(booking_id)
    .bind(paid)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(not_confirmed());
    }
    tx.commit().await?;
    Ok(())
}

pub async fn mark_paid_at_venue(
    state: &AppState,
    owner_id: Uuid,
    raw_id: &str,
    paid: bool,
) -> Result<PaidAtVenueResponse, AppError> {
    let found: Option<(String, String, String)> = sqlx::query_as(
        r#"SELECT b."courtId"::text, v.id::text, v."ownerId"::text
           FROM "Booking" b
           JOIN "Court" c ON c.id = b."courtId"
           JOIN "Venue" v ON v.id = c."venueId"
           WHERE b.id = $1::text::uuid"#,
    )
    .bind(raw_id)
    .fetch_optional(&state.db)
    .await?;
    let (court_id, venue_id, venue_owner) = found.ok_or_else(not_found)?;
    let owner = VenueScope::Owner(owner_id);
    if !super::rows::in_scope(owner, &venue_id, &venue_owner)? {
        return Err(not_found());
    }
    conflict_on_deadlock(
        || paid_transaction(state, &court_id, raw_id, owner, paid),
        MSG_BUSY,
    )
    .await?;
    Ok(PaidAtVenueResponse {
        id: raw_id.to_owned(),
        paid_at_venue: paid,
    })
}
