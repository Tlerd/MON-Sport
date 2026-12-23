use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::conflict_on_deadlock;
use crate::modules::venues::owner_service::VenueScope;
use crate::shared::booking::{BookingSource, BookingStatus};
use crate::shared::booking_time::{
    CancelDecision, USER_CANCEL_WINDOW_MS, from_unix_ms, user_cancel_decision,
};
use crate::shared::booking_views::{BookingView, MyBookingView};
use crate::shared::convert::{db_uuid, instant_ms};
use crate::shared::messages::{
    MSG_BOOKING_NOT_FOUND, MSG_BUSY, MSG_CALL_OWNER, MSG_NOT_CANCELLABLE, MSG_PENDING_REJECT,
};

use super::rows::{DetailRow, fetch_detail};
use super::store::{ExpireBy, cancel_match_of_booking, expire_bookings, lock_court, lock_venue_of};

#[derive(Debug, Clone, Copy)]
enum Canceller {
    User(Uuid),
    Owner(Uuid),
}

impl Canceller {
    fn sees(self, row: &DetailRow) -> Result<bool, AppError> {
        match self {
            Self::User(id) => Ok(row.booking.source == BookingSource::App
                && db_uuid(&row.booking.created_by_id)? == id),
            Self::Owner(id) => row.owned_by(VenueScope::Owner(id)),
        }
    }

    fn may_cancel(self, row: &DetailRow, now_ms: i64) -> Result<bool, AppError> {
        let booking = &row.booking;
        if !self.sees(row)? || booking.start_ms <= now_ms {
            return Ok(false);
        }
        Ok(match self {
            Self::User(_) => {
                booking.status == BookingStatus::Pending
                    || (booking.status == BookingStatus::Confirmed
                        && i128::from(booking.start_ms)
                            >= i128::from(now_ms) + USER_CANCEL_WINDOW_MS)
            }
            Self::Owner(_) => booking.status == BookingStatus::Confirmed,
        })
    }
}

pub async fn find_court_id(pool: &PgPool, booking_id: &str) -> Result<String, AppError> {
    sqlx::query_scalar(r#"SELECT "courtId"::text FROM "Booking" WHERE id = $1::text::uuid"#)
        .bind(booking_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::not_found(MSG_BOOKING_NOT_FOUND))
}

async fn cancel_transaction(
    state: &AppState,
    court_id: &str,
    booking_id: &str,
    who: Canceller,
    now_ms: i64,
) -> Result<(bool, DetailRow), AppError> {
    let not_found = || AppError::not_found(MSG_BOOKING_NOT_FOUND);
    let mut tx = state.db.begin().await?;
    lock_venue_of(&mut tx, court_id, None).await?;
    lock_court(&mut tx, court_id).await?;
    let before = fetch_detail(&mut tx, booking_id)
        .await?
        .ok_or_else(not_found)?;
    if !who.sees(&before)? {
        return Err(not_found());
    }
    expire_bookings(&mut tx, ExpireBy::Booking, booking_id, now_ms).await?;
    let current = fetch_detail(&mut tx, booking_id)
        .await?
        .ok_or_else(not_found)?;
    let cancelled = who.may_cancel(&current, now_ms)?
        && sqlx::query(
            r#"UPDATE "Booking" SET status = 'CANCELLED',
                   "cancelledAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
               WHERE id = $1::text::uuid AND status = $3::text::"BookingStatus""#,
        )
        .bind(booking_id)
        .bind(now_ms)
        .bind(current.booking.status.as_str())
        .execute(&mut *tx)
        .await?
        .rows_affected()
            > 0;
    if cancelled {
        cancel_match_of_booking(&mut tx, state.clock.as_ref(), booking_id).await?;
    }
    let after = fetch_detail(&mut tx, booking_id)
        .await?
        .ok_or_else(not_found)?;
    tx.commit().await?;
    Ok((cancelled, after))
}

async fn cancel_under_lock(
    state: &AppState,
    booking_id: Uuid,
    who: Canceller,
    now_ms: i64,
) -> Result<(bool, DetailRow), AppError> {
    let id = booking_id.to_string();
    let court_id = find_court_id(&state.db, &id).await?;
    conflict_on_deadlock(
        || cancel_transaction(state, &court_id, &id, who, now_ms),
        MSG_BUSY,
    )
    .await
}

pub async fn cancel_own(
    state: &AppState,
    user_id: Uuid,
    booking_id: Uuid,
) -> Result<MyBookingView, AppError> {
    let now = state.clock.now();
    let (cancelled, row) = cancel_under_lock(
        state,
        booking_id,
        Canceller::User(user_id),
        instant_ms(now)?,
    )
    .await?;
    if !cancelled {
        let call_owner = from_unix_ms(i128::from(row.booking.start_ms)).is_some_and(|start| {
            user_cancel_decision(row.booking.status, start, now) == CancelDecision::CallOwner
        });
        return Err(AppError::conflict_nestjs(if call_owner {
            MSG_CALL_OWNER
        } else {
            MSG_NOT_CANCELLABLE
        }));
    }
    row.my_view()
}

pub async fn cancel_as_owner(
    state: &AppState,
    owner_id: Uuid,
    booking_id: Uuid,
) -> Result<BookingView, AppError> {
    let now_ms = instant_ms(state.clock.now())?;
    let (cancelled, row) =
        cancel_under_lock(state, booking_id, Canceller::Owner(owner_id), now_ms).await?;
    if !cancelled {
        return Err(AppError::conflict_nestjs(
            if row.booking.status == BookingStatus::Pending {
                MSG_PENDING_REJECT
            } else {
                MSG_NOT_CANCELLABLE
            },
        ));
    }
    row.booking.view()
}
