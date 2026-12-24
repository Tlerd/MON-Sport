use sqlx::FromRow;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::conflict_on_deadlock;
use crate::shared::booking::BookingStatus;
use crate::shared::booking_time::DAY_MS;
use crate::shared::convert::{db_uuid, instant_ms};
use crate::shared::match_input::Rating;
use crate::shared::match_views::PlayerRatingView;
use crate::shared::messages::{
    MSG_BUSY, MSG_FORBIDDEN, MSG_RATE_CANCELLED, MSG_RATE_NOT_PLAYER, MSG_RATE_TOO_EARLY,
    MSG_RATE_TOO_LATE,
};

use super::players::{Target, find_target, lock_match_for_player};
use super::rows::{booking_of_match, sync_by_booking};

const RATE_WINDOW_DAYS: i128 = 7;

#[derive(FromRow)]
struct RatedRow {
    #[sqlx(rename = "userId")]
    user_id: String,
    name: String,
    stars: Option<i32>,
    #[sqlx(rename = "noShow")]
    no_show: Option<bool>,
}

fn require_host(host_id: &str, caller: Uuid) -> Result<(), AppError> {
    if db_uuid(host_id)? != caller {
        return Err(AppError::forbidden(MSG_FORBIDDEN));
    }
    Ok(())
}

pub async fn list(
    state: &AppState,
    caller: Uuid,
    match_id: Uuid,
) -> Result<Vec<PlayerRatingView>, AppError> {
    let id = match_id.to_string();
    let (booking_id, host_id) = booking_of_match(&state.db, &id).await?;
    require_host(&host_id, caller)?;
    sync_by_booking(&state.db, &booking_id, instant_ms(state.clock.now())?).await?;
    let rows: Vec<RatedRow> = sqlx::query_as(
        r#"SELECT mp."userId"::text AS "userId", u.name, r.stars, r."noShow"
           FROM "MatchPlayer" mp
           JOIN "User" u ON u.id = mp."userId"
           LEFT JOIN "PlayerRating" r ON r."matchId" = mp."matchId" AND r."playerId" = mp."userId"
           WHERE mp."matchId" = $1::text::uuid AND mp.status = 'ACTIVE' AND mp."userId" <> $2::text::uuid
           ORDER BY mp."joinedAt" ASC, mp."userId" ASC"#,
    )
    .bind(&id)
    .bind(&host_id)
    .fetch_all(&state.db)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(PlayerRatingView {
                user_id: db_uuid(&row.user_id)?,
                name: row.name,
                stars: row.stars,
                no_show: row.no_show,
            })
        })
        .collect()
}

async fn rate_once(
    state: &AppState,
    target: &Target,
    player: Uuid,
    rating: Rating,
    now_ms: i64,
) -> Result<PlayerRatingView, AppError> {
    let mut tx = state.db.begin().await?;
    let current = lock_match_for_player(&mut tx, target, player, now_ms).await?;
    let refused =
        if current.status == "CANCELLED" || current.booking_status != BookingStatus::Confirmed {
            Some(MSG_RATE_CANCELLED)
        } else if now_ms < current.start_ms {
            Some(MSG_RATE_TOO_EARLY)
        } else if i128::from(now_ms) > i128::from(current.start_ms) + RATE_WINDOW_DAYS * DAY_MS {
            Some(MSG_RATE_TOO_LATE)
        } else if db_uuid(&target.host_id)? == player
            || current.player_status.as_deref() != Some("ACTIVE")
        {
            Some(MSG_RATE_NOT_PLAYER)
        } else {
            None
        };
    if let Some(message) = refused {
        tx.commit().await?;
        return Err(AppError::bad_request(message));
    }
    let name: String = sqlx::query_scalar(r#"SELECT name FROM "User" WHERE id = $1::text::uuid"#)
        .bind(player.to_string())
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::bad_request(MSG_RATE_NOT_PLAYER))?;
    sqlx::query(
        r#"INSERT INTO "PlayerRating" ("matchId", "raterId", "playerId", stars, "noShow", "createdAt", "updatedAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, $4, $5,
               to_timestamp($6::bigint::double precision / 1000)::timestamptz(3),
               to_timestamp($6::bigint::double precision / 1000)::timestamptz(3))
           ON CONFLICT ("matchId", "playerId") DO UPDATE SET
               "raterId" = EXCLUDED."raterId", stars = EXCLUDED.stars,
               "noShow" = EXCLUDED."noShow", "updatedAt" = EXCLUDED."updatedAt""#,
    )
    .bind(&target.match_id)
    .bind(&target.host_id)
    .bind(player.to_string())
    .bind(rating.stars)
    .bind(rating.no_show)
    .bind(now_ms)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(PlayerRatingView {
        user_id: player,
        name,
        stars: rating.stars,
        no_show: Some(rating.no_show),
    })
}

pub async fn rate(
    state: &AppState,
    caller: Uuid,
    match_id: Uuid,
    player: Uuid,
    rating: Rating,
) -> Result<PlayerRatingView, AppError> {
    let target = find_target(state, match_id).await?;
    require_host(&target.host_id, caller)?;
    let now_ms = instant_ms(state.clock.now())?;
    conflict_on_deadlock(
        || rate_once(state, &target, player, rating, now_ms),
        MSG_BUSY,
    )
    .await
}
