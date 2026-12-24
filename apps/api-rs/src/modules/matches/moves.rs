use sqlx::PgConnection;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::conflict_on_deadlock;
use crate::modules::notifications::service::create_notification;
use crate::shared::convert::{db_uuid, instant_ms};
use crate::shared::match_views::{JoinMode, MatchDetailView};
use crate::shared::messages::{
    MSG_ALREADY_IN_MATCH, MSG_BUSY, MSG_HOST_CANNOT_LEAVE, MSG_JOIN_REJECTED, MSG_LEAVE_STARTED,
    MSG_MATCH_FULL, MSG_NOT_IN_MATCH, MSG_NOT_JOINABLE, MSG_NOT_LEAVABLE,
};
use crate::shared::notification::NotificationType;

use super::players::{
    Locked, Target, find_target, lock_match_for_player, notify_lobby, set_joined_count,
};
use super::rows::{Detail, load_detail};

async fn upsert_player(
    conn: &mut PgConnection,
    match_id: &str,
    user_id: Uuid,
    status: &str,
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"INSERT INTO "MatchPlayer" ("matchId", "userId", status, "joinedAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::"MatchPlayerStatus",
               to_timestamp($4::bigint::double precision / 1000)::timestamptz(3))
           ON CONFLICT ("matchId", "userId") DO UPDATE SET
               status = EXCLUDED.status, "joinedAt" = EXCLUDED."joinedAt",
               "leftAt" = CASE WHEN EXCLUDED.status = 'ACTIVE' THEN NULL ELSE "MatchPlayer"."leftAt" END"#,
    )
    .bind(match_id)
    .bind(user_id.to_string())
    .bind(status)
    .bind(now_ms)
    .execute(conn)
    .await?;
    Ok(())
}

async fn apply_join(
    conn: &mut PgConnection,
    state: &AppState,
    target: &Target,
    current: &Locked,
    user_id: Uuid,
    now_ms: i64,
) -> Result<Result<(), &'static str>, AppError> {
    if !current.is_live(now_ms) {
        return Ok(Err(MSG_NOT_JOINABLE));
    }
    let mine = current.player_status.as_deref();
    if mine == Some("ACTIVE") {
        return Ok(Err(MSG_ALREADY_IN_MATCH));
    }
    if current.join_mode == JoinMode::Approval {
        if mine == Some("REJECTED") {
            return Ok(Err(MSG_JOIN_REJECTED));
        }
        if mine != Some("PENDING") {
            upsert_player(conn, &target.match_id, user_id, "PENDING", now_ms).await?;
            create_notification(
                conn,
                state.clock.as_ref(),
                &target.host_id,
                NotificationType::MatchJoinRequested,
                &target.booking_id,
                Some(&target.match_id),
            )
            .await?;
            notify_lobby(conn, &target.match_id).await?;
        }
        return Ok(Ok(()));
    }
    if current.is_full() {
        return Ok(Err(MSG_MATCH_FULL));
    }
    upsert_player(conn, &target.match_id, user_id, "ACTIVE", now_ms).await?;
    set_joined_count(
        conn,
        &target.match_id,
        current.joined_count + 1,
        current.capacity,
    )
    .await?;
    Ok(Ok(()))
}

async fn apply_leave(
    conn: &mut PgConnection,
    target: &Target,
    current: &Locked,
    user_id: Uuid,
    now_ms: i64,
) -> Result<Result<(), &'static str>, AppError> {
    if db_uuid(&target.host_id)? == user_id {
        return Ok(Err(MSG_HOST_CANNOT_LEAVE));
    }
    let mine = current.player_status.as_deref();
    let user = user_id.to_string();
    if mine == Some("PENDING") {
        if !current.is_live(now_ms) {
            return Ok(Err(MSG_NOT_IN_MATCH));
        }
        let sql = if current.left_ms.is_some() {
            r#"UPDATE "MatchPlayer" SET status = 'LEFT', "joinedAt" = "leftAt"
               WHERE "matchId" = $1::text::uuid AND "userId" = $2::text::uuid"#
        } else {
            r#"DELETE FROM "MatchPlayer" WHERE "matchId" = $1::text::uuid AND "userId" = $2::text::uuid"#
        };
        sqlx::query(sql)
            .bind(&target.match_id)
            .bind(&user)
            .execute(&mut *conn)
            .await?;
        notify_lobby(conn, &target.match_id).await?;
        return Ok(Ok(()));
    }
    if mine != Some("ACTIVE") {
        return Ok(Err(MSG_NOT_IN_MATCH));
    }
    if !current.is_open() {
        return Ok(Err(MSG_NOT_LEAVABLE));
    }
    if current.start_ms <= now_ms {
        return Ok(Err(MSG_LEAVE_STARTED));
    }
    sqlx::query(
        r#"UPDATE "MatchPlayer" SET status = 'LEFT',
               "leftAt" = to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)
           WHERE "matchId" = $1::text::uuid AND "userId" = $2::text::uuid"#,
    )
    .bind(&target.match_id)
    .bind(&user)
    .bind(now_ms)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        r#"UPDATE "Match" SET "joinedCount" = $2, status = 'OPEN' WHERE id = $1::text::uuid"#,
    )
    .bind(&target.match_id)
    .bind(current.joined_count - 1)
    .execute(conn)
    .await?;
    Ok(Ok(()))
}

#[derive(Debug, Clone, Copy)]
enum Move {
    Join,
    Leave,
}

async fn move_once(
    state: &AppState,
    target: &Target,
    user_id: Uuid,
    now_ms: i64,
    action: Move,
) -> Result<Detail, AppError> {
    let mut tx = state.db.begin().await?;
    let current = lock_match_for_player(&mut tx, target, user_id, now_ms).await?;
    let applied = match action {
        Move::Join => apply_join(&mut tx, state, target, &current, user_id, now_ms).await?,
        Move::Leave => apply_leave(&mut tx, target, &current, user_id, now_ms).await?,
    };
    if let Err(message) = applied {
        tx.commit().await?;
        return Err(AppError::conflict_nestjs(message));
    }
    let detail = load_detail(&mut tx, &target.match_id, user_id).await?;
    tx.commit().await?;
    Ok(detail)
}

async fn move_player(
    state: &AppState,
    user_id: Uuid,
    match_id: Uuid,
    action: Move,
) -> Result<MatchDetailView, AppError> {
    let target = find_target(state, match_id).await?;
    let now_ms = instant_ms(state.clock.now())?;
    conflict_on_deadlock(
        || move_once(state, &target, user_id, now_ms, action),
        MSG_BUSY,
    )
    .await?
    .view(user_id, now_ms)
}

pub async fn join(
    state: &AppState,
    user_id: Uuid,
    match_id: Uuid,
) -> Result<MatchDetailView, AppError> {
    move_player(state, user_id, match_id, Move::Join).await
}

pub async fn leave(
    state: &AppState,
    user_id: Uuid,
    match_id: Uuid,
) -> Result<MatchDetailView, AppError> {
    move_player(state, user_id, match_id, Move::Leave).await
}
