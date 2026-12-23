use sqlx::FromRow;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::conflict_on_deadlock;
use crate::modules::notifications::service::create_notification;
use crate::shared::convert::{db_uuid, instant_ms, iso_from_ms};
use crate::shared::match_views::{MatchDetailView, MatchRequestView, PlayerReputation};
use crate::shared::messages::{
    MSG_BUSY, MSG_FORBIDDEN, MSG_JOIN_REQUEST_EXPIRED, MSG_JOIN_REQUEST_NOT_PENDING,
    MSG_MATCH_FULL, MSG_REQUEST_NOT_FOUND,
};
use crate::shared::notification::NotificationType;

use super::players::{Target, find_target, lock_match_for_player, notify_lobby, set_joined_count};
use super::rows::{Detail, load_detail, sync_by_booking};

#[derive(FromRow)]
struct RequestRow {
    #[sqlx(rename = "userId")]
    user_id: String,
    name: String,
    phone: String,
    #[sqlx(rename = "joinedMs")]
    joined_ms: i64,
    #[sqlx(rename = "ratingAvg")]
    rating_avg: Option<f64>,
    #[sqlx(rename = "ratingCount")]
    rating_count: i32,
    #[sqlx(rename = "noShowCount")]
    no_show_count: i32,
}

async fn host_target(state: &AppState, host_id: Uuid, match_id: Uuid) -> Result<Target, AppError> {
    let target = find_target(state, match_id).await?;
    if db_uuid(&target.host_id)? != host_id {
        return Err(AppError::forbidden(MSG_FORBIDDEN));
    }
    Ok(target)
}

pub async fn list(
    state: &AppState,
    host_id: Uuid,
    match_id: Uuid,
) -> Result<Vec<MatchRequestView>, AppError> {
    let target = host_target(state, host_id, match_id).await?;
    let now_ms = instant_ms(state.clock.now())?;
    sync_by_booking(&state.db, &target.booking_id, now_ms).await?;
    let live: bool = sqlx::query_scalar(
        r#"SELECT EXISTS (SELECT 1 FROM "Match" m JOIN "Booking" b ON b.id = m."bookingId"
           WHERE m.id = $1::text::uuid AND m.status IN ('OPEN', 'FULL')
             AND b."startAt" > to_timestamp($2::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(&target.match_id)
    .bind(now_ms)
    .fetch_one(&state.db)
    .await?;
    if !live {
        return Ok(Vec::new());
    }
    let rows: Vec<RequestRow> = sqlx::query_as(
        r#"SELECT mp."userId"::text AS "userId", u.name, u.phone,
               (EXTRACT(EPOCH FROM mp."joinedAt") * 1000)::bigint AS "joinedMs",
               r."ratingAvg", COALESCE(r."ratingCount", 0) AS "ratingCount",
               COALESCE(r."noShowCount", 0) AS "noShowCount"
           FROM "MatchPlayer" mp
           JOIN "User" u ON u.id = mp."userId"
           LEFT JOIN LATERAL (
               SELECT ROUND(AVG("stars")::numeric, 1)::float8 AS "ratingAvg",
                      COUNT("stars")::int AS "ratingCount",
                      (COUNT(*) FILTER (WHERE "noShow"))::int AS "noShowCount"
               FROM "PlayerRating" WHERE "playerId" = mp."userId"
           ) r ON TRUE
           WHERE mp."matchId" = $1::text::uuid AND mp.status = 'PENDING'
           ORDER BY mp."joinedAt" ASC, mp."userId" ASC"#,
    )
    .bind(&target.match_id)
    .fetch_all(&state.db)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(MatchRequestView {
                user_id: db_uuid(&row.user_id)?,
                requested_at: iso_from_ms(row.joined_ms)?,
                reputation: PlayerReputation {
                    rating_avg: row.rating_avg,
                    rating_count: row.rating_count,
                    no_show_count: row.no_show_count,
                },
                name: row.name,
                phone: row.phone,
            })
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Approve,
    Reject,
}

struct Ruling<'a> {
    target: &'a Target,
    host_id: Uuid,
    user_id: Uuid,
    now_ms: i64,
    decision: Decision,
}

async fn decide_once(state: &AppState, ruling: &Ruling<'_>) -> Result<Detail, AppError> {
    let target = ruling.target;
    let user = ruling.user_id.to_string();
    let mut tx = state.db.begin().await?;
    let current = lock_match_for_player(&mut tx, target, ruling.user_id, ruling.now_ms).await?;
    let refused = if !current.is_live(ruling.now_ms) {
        Some(MSG_JOIN_REQUEST_EXPIRED)
    } else {
        match current.player_status.as_deref() {
            None => return Err(AppError::not_found(MSG_REQUEST_NOT_FOUND)),
            Some("PENDING") => (ruling.decision == Decision::Approve && current.is_full())
                .then_some(MSG_MATCH_FULL),
            Some(_) => Some(MSG_JOIN_REQUEST_NOT_PENDING),
        }
    };
    if let Some(message) = refused {
        tx.commit().await?;
        return Err(AppError::conflict_nestjs(message));
    }
    let (sql, kind) = match ruling.decision {
        Decision::Reject => (
            r#"UPDATE "MatchPlayer" SET status = 'REJECTED'
               WHERE "matchId" = $1::text::uuid AND "userId" = $2::text::uuid AND $3::bigint IS NOT NULL"#,
            NotificationType::MatchJoinRejected,
        ),
        Decision::Approve => (
            r#"UPDATE "MatchPlayer" SET status = 'ACTIVE', "leftAt" = NULL,
                   "joinedAt" = to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)
               WHERE "matchId" = $1::text::uuid AND "userId" = $2::text::uuid"#,
            NotificationType::MatchJoinApproved,
        ),
    };
    sqlx::query(sql)
        .bind(&target.match_id)
        .bind(&user)
        .bind(ruling.now_ms)
        .execute(&mut *tx)
        .await?;
    if ruling.decision == Decision::Approve {
        set_joined_count(
            &mut tx,
            &target.match_id,
            current.joined_count + 1,
            current.capacity,
        )
        .await?;
    }
    create_notification(
        &mut tx,
        state.clock.as_ref(),
        &user,
        kind,
        &target.booking_id,
        Some(&target.match_id),
    )
    .await?;
    if ruling.decision == Decision::Reject {
        notify_lobby(&mut tx, &target.match_id).await?;
    }
    let detail = load_detail(&mut tx, &target.match_id, ruling.host_id).await?;
    tx.commit().await?;
    Ok(detail)
}

pub async fn decide(
    state: &AppState,
    host_id: Uuid,
    match_id: Uuid,
    user_id: Uuid,
    decision: Decision,
) -> Result<MatchDetailView, AppError> {
    let target = host_target(state, host_id, match_id).await?;
    let ruling = Ruling {
        target: &target,
        host_id,
        user_id,
        now_ms: instant_ms(state.clock.now())?,
        decision,
    };
    conflict_on_deadlock(|| decide_once(state, &ruling), MSG_BUSY)
        .await?
        .view(host_id, ruling.now_ms)
}
