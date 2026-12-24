use sqlx::{FromRow, PgConnection};

use crate::error::AppError;
use crate::modules::auth::AuthEventKind;
use crate::shared::convert::{db_uuid, iso_from_ms, iso_from_ms_opt};
use crate::shared::notification::NotificationType;

use super::types::{ExportAuthEvent, ExportNotification, ExportRating};

#[derive(FromRow)]
struct RatingRow {
    #[sqlx(rename = "matchId")]
    match_id: String,
    #[sqlx(rename = "raterId")]
    rater_id: String,
    #[sqlx(rename = "playerId")]
    player_id: String,
    stars: Option<i32>,
    #[sqlx(rename = "noShow")]
    no_show: bool,
    #[sqlx(rename = "createdMs")]
    created_ms: i64,
    #[sqlx(rename = "updatedMs")]
    updated_ms: i64,
}

#[derive(FromRow)]
struct NotificationRow {
    id: String,
    #[sqlx(rename = "userId")]
    user_id: String,
    kind: NotificationType,
    #[sqlx(rename = "bookingId")]
    booking_id: String,
    #[sqlx(rename = "matchId")]
    match_id: Option<String>,
    #[sqlx(rename = "readMs")]
    read_ms: Option<i64>,
    #[sqlx(rename = "pushedMs")]
    pushed_ms: Option<i64>,
    #[sqlx(rename = "createdMs")]
    created_ms: i64,
}

#[derive(FromRow)]
struct AuthEventRow {
    id: String,
    #[sqlx(rename = "userId")]
    user_id: String,
    kind: AuthEventKind,
    #[sqlx(rename = "atMs")]
    at_ms: i64,
    ip: String,
    #[sqlx(rename = "sourcePort")]
    source_port: Option<i32>,
}

pub(super) async fn fetch_ratings(
    conn: &mut PgConnection,
    user_id: &str,
) -> Result<Vec<ExportRating>, AppError> {
    let rows: Vec<RatingRow> = sqlx::query_as(
        r#"SELECT "matchId"::text AS "matchId", "raterId"::text AS "raterId",
                  "playerId"::text AS "playerId", stars, "noShow",
                  (EXTRACT(EPOCH FROM "createdAt") * 1000)::bigint AS "createdMs",
                  (EXTRACT(EPOCH FROM "updatedAt") * 1000)::bigint AS "updatedMs"
           FROM "PlayerRating"
           WHERE "raterId" = $1::text::uuid OR "playerId" = $1::text::uuid
           ORDER BY "createdAt" ASC, "matchId" ASC, "playerId" ASC"#,
    )
    .bind(user_id)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok(ExportRating {
                match_id: db_uuid(&r.match_id)?,
                rater_id: db_uuid(&r.rater_id)?,
                player_id: db_uuid(&r.player_id)?,
                stars: r.stars,
                no_show: r.no_show,
                created_at: iso_from_ms(r.created_ms)?,
                updated_at: iso_from_ms(r.updated_ms)?,
            })
        })
        .collect()
}

pub(super) async fn fetch_notifications(
    conn: &mut PgConnection,
    user_id: &str,
) -> Result<Vec<ExportNotification>, AppError> {
    let rows: Vec<NotificationRow> = sqlx::query_as(
        r#"SELECT id::text AS id, "userId"::text AS "userId", type AS kind,
                  "bookingId"::text AS "bookingId", "matchId"::text AS "matchId",
                  (EXTRACT(EPOCH FROM "readAt") * 1000)::bigint AS "readMs",
                  (EXTRACT(EPOCH FROM "pushedAt") * 1000)::bigint AS "pushedMs",
                  (EXTRACT(EPOCH FROM "createdAt") * 1000)::bigint AS "createdMs"
           FROM "Notification"
           WHERE "userId" = $1::text::uuid
           ORDER BY "createdAt" ASC, id ASC"#,
    )
    .bind(user_id)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok(ExportNotification {
                id: db_uuid(&r.id)?,
                user_id: db_uuid(&r.user_id)?,
                kind: r.kind,
                booking_id: db_uuid(&r.booking_id)?,
                match_id: r.match_id.as_deref().map(db_uuid).transpose()?,
                read_at: iso_from_ms_opt(r.read_ms)?,
                pushed_at: iso_from_ms_opt(r.pushed_ms)?,
                created_at: iso_from_ms(r.created_ms)?,
            })
        })
        .collect()
}

pub(super) async fn fetch_auth_events(
    conn: &mut PgConnection,
    user_id: &str,
) -> Result<Vec<ExportAuthEvent>, AppError> {
    let rows: Vec<AuthEventRow> = sqlx::query_as(
        r#"SELECT id::text AS id, "userId"::text AS "userId", kind,
                  (EXTRACT(EPOCH FROM at) * 1000)::bigint AS "atMs",
                  ip, "sourcePort"
           FROM "AuthEvent"
           WHERE "userId" = $1::text::uuid
           ORDER BY at ASC, id ASC"#,
    )
    .bind(user_id)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok(ExportAuthEvent {
                id: db_uuid(&r.id)?,
                user_id: db_uuid(&r.user_id)?,
                kind: r.kind,
                at: iso_from_ms(r.at_ms)?,
                ip: r.ip,
                source_port: r.source_port,
            })
        })
        .collect()
}
