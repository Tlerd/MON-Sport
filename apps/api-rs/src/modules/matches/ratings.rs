use sqlx::FromRow;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::shared::booking::BookingStatus;
use crate::shared::booking_time::DAY_MS;
use crate::shared::convert::{db_uuid, instant_ms};
use crate::shared::match_input::Rating;
use crate::shared::match_views::PlayerRatingView;
use crate::shared::messages::{
    MSG_FORBIDDEN, MSG_RATE_CANCELLED, MSG_RATE_NOT_PLAYER, MSG_RATE_TOO_EARLY, MSG_RATE_TOO_LATE,
};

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

pub async fn rate(
    state: &AppState,
    caller: Uuid,
    match_id: Uuid,
    player: Uuid,
    rating: Rating,
) -> Result<PlayerRatingView, AppError> {
    let id = match_id.to_string();
    let (booking_id, host_id) = booking_of_match(&state.db, &id).await?;
    let now_ms = instant_ms(state.clock.now())?;
    sync_by_booking(&state.db, &booking_id, now_ms).await?;
    require_host(&host_id, caller)?;
    let (status, booking_status, start_ms): (String, BookingStatus, i64) = sqlx::query_as(
        r#"SELECT m.status::text, b.status, (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint
           FROM "Match" m JOIN "Booking" b ON b.id = m."bookingId" WHERE m.id = $1::text::uuid"#,
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;
    if status == "CANCELLED" || booking_status != BookingStatus::Confirmed {
        return Err(AppError::bad_request(MSG_RATE_CANCELLED));
    }
    if now_ms < start_ms {
        return Err(AppError::bad_request(MSG_RATE_TOO_EARLY));
    }
    if i128::from(now_ms) > i128::from(start_ms) + RATE_WINDOW_DAYS * DAY_MS {
        return Err(AppError::bad_request(MSG_RATE_TOO_LATE));
    }
    if db_uuid(&host_id)? == player {
        return Err(AppError::bad_request(MSG_RATE_NOT_PLAYER));
    }
    let name: String = sqlx::query_scalar(
        r#"SELECT u.name FROM "MatchPlayer" mp JOIN "User" u ON u.id = mp."userId"
           WHERE mp."matchId" = $1::text::uuid AND mp."userId" = $2::text::uuid AND mp.status = 'ACTIVE'"#,
    )
    .bind(&id)
    .bind(player.to_string())
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::bad_request(MSG_RATE_NOT_PLAYER))?;
    sqlx::query(
        r#"INSERT INTO "PlayerRating" ("matchId", "raterId", "playerId", stars, "noShow", "updatedAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, $4, $5, now())
           ON CONFLICT ("matchId", "playerId") DO UPDATE SET
               "raterId" = EXCLUDED."raterId", stars = EXCLUDED.stars,
               "noShow" = EXCLUDED."noShow", "updatedAt" = now()"#,
    )
    .bind(&id)
    .bind(&host_id)
    .bind(player.to_string())
    .bind(rating.stars)
    .bind(rating.no_show)
    .execute(&state.db)
    .await?;
    Ok(PlayerRatingView {
        user_id: player,
        name,
        stars: rating.stars,
        no_show: Some(rating.no_show),
    })
}
