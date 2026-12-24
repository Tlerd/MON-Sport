use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::retry_on_deadlock;
use crate::modules::notifications::service::create_notification;
use crate::shared::booking::{BookingSource, BookingStatus};
use crate::shared::booking_input::SlotRequest;
use crate::shared::booking_time::{booking_price, confirm_deadline};
use crate::shared::booking_views::{BookingView, MyBookingView};
use crate::shared::convert::instant_ms;
use crate::shared::messages::{MSG_BUSY, MSG_DEADLINE_PASSED, MSG_INVALID};
use crate::shared::notification::NotificationType;

use super::rows::{DetailRow, detail_sql};
use super::store::{
    ExpireBy, FinishBy, NewBooking, assert_open, assert_slot, expire_bookings, find_court,
    finish_past_matches, insert_booking, lock_court, taken_on_overlap,
};

struct AppRequest<'a> {
    user_id: Uuid,
    court_id: String,
    slot: &'a SlotRequest,
    deadline_ms: i64,
    now_ms: i64,
}

async fn insert_once(state: &AppState, request: &AppRequest<'_>) -> Result<BookingView, AppError> {
    let slot = request.slot;
    let mut tx = state.db.begin().await?;
    lock_court(&mut tx, &request.court_id).await?;
    let court = find_court(&mut tx, &request.court_id).await?;
    assert_open(&court, slot.start_at, slot.end_at)?;
    expire_bookings(&mut tx, ExpireBy::Court, &court.id, request.now_ms).await?;
    let created = insert_booking(
        &mut tx,
        &NewBooking {
            court: &court,
            series_id: None,
            start_ms: instant_ms(slot.start_at)?,
            end_ms: instant_ms(slot.end_at)?,
            status: BookingStatus::Pending,
            source: BookingSource::App,
            created_by: request.user_id,
            customer_name: None,
            customer_phone: None,
            price_total: booking_price(
                slot.start_at,
                slot.end_at,
                court.price_normal,
                court.price_peak,
            ),
            deadline_ms: Some(request.deadline_ms),
            confirmed_ms: None,
            created_ms: request.now_ms,
        },
    )
    .await?;
    create_notification(
        &mut tx,
        state.clock.as_ref(),
        &court.owner_id,
        NotificationType::BookingRequested,
        &created.id,
        None,
    )
    .await?;
    let view = created.view()?;
    tx.commit().await?;
    Ok(view)
}

pub async fn request(
    state: &AppState,
    user_id: Uuid,
    slot: &SlotRequest,
) -> Result<BookingView, AppError> {
    let now = state.clock.now();
    assert_slot(slot.start_at, slot.end_at)?;
    let court_id = slot.court_id.to_string();
    let court = find_court(&mut *state.db.acquire().await?, &court_id).await?;
    assert_open(&court, slot.start_at, slot.end_at)?;
    let deadline =
        confirm_deadline(now, slot.start_at).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
    if deadline < now {
        return Err(AppError::bad_request(MSG_DEADLINE_PASSED));
    }
    let request = AppRequest {
        user_id,
        court_id,
        slot,
        deadline_ms: instant_ms(deadline)?,
        now_ms: instant_ms(now)?,
    };
    retry_on_deadlock(
        || async { insert_once(state, &request).await.map_err(taken_on_overlap) },
        Some(MSG_BUSY),
    )
    .await
}

async fn sync_mine(state: &AppState, user_id: &str) -> Result<(), AppError> {
    let now_ms = instant_ms(state.clock.now())?;
    let mut conn = state.db.acquire().await?;
    expire_bookings(&mut conn, ExpireBy::Creator, user_id, now_ms).await?;
    finish_past_matches(&mut conn, FinishBy::Creator, user_id, now_ms).await?;
    Ok(())
}

async fn rows_of(pool: &PgPool, user_id: &str) -> Result<Vec<DetailRow>, AppError> {
    let sql = format!(
        r#"{} ORDER BY b."createdAt" DESC, b.id DESC"#,
        detail_sql(
            r#"b."createdById" = $1::text::uuid AND b."endAt" <= '9999-12-31 23:59:59.999+00'"#
        )
    );
    Ok(sqlx::query_as(&sql).bind(user_id).fetch_all(pool).await?)
}

pub async fn mine(state: &AppState, user_id: Uuid) -> Result<Vec<MyBookingView>, AppError> {
    let user = user_id.to_string();
    retry_on_deadlock(|| sync_mine(state, &user), Some(MSG_BUSY)).await?;
    rows_of(&state.db, &user)
        .await?
        .iter()
        .map(DetailRow::my_view)
        .collect()
}
