use axum::http::StatusCode;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::Clock;
use crate::shared::booking_time::from_unix_ms;
use crate::shared::convert::{db_uuid, instant_ms, iso_from_ms, iso_from_ms_opt};
use crate::shared::messages::MSG_NOTIFICATION_NOT_FOUND;
use crate::shared::notification::{
    NotificationItemView, NotificationReadAllResponse, NotificationReadResponse, NotificationType,
    NotificationsListResponse, format_notification_content,
};

const LIST_LIMIT: i64 = 50;

#[derive(FromRow)]
struct NotificationRow {
    id: String,
    kind: NotificationType,
    #[sqlx(rename = "bookingId")]
    booking_id: String,
    #[sqlx(rename = "matchId")]
    match_id: Option<String>,
    #[sqlx(rename = "readMs")]
    read_ms: Option<i64>,
    #[sqlx(rename = "createdMs")]
    created_ms: i64,
    #[sqlx(rename = "venueName")]
    venue_name: String,
    #[sqlx(rename = "courtName")]
    court_name: String,
    #[sqlx(rename = "startMs")]
    start_ms: i64,
    #[sqlx(rename = "endMs")]
    end_ms: i64,
}

impl NotificationRow {
    fn view(&self) -> Result<NotificationItemView, AppError> {
        let start_dt = from_unix_ms(i128::from(self.start_ms))
            .ok_or_else(|| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Time error"))?;
        let end_dt = from_unix_ms(i128::from(self.end_ms))
            .ok_or_else(|| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Time error"))?;
        let (title, message) = format_notification_content(
            self.kind,
            &self.venue_name,
            &self.court_name,
            start_dt,
            end_dt,
        )
        .ok_or_else(|| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Time format error"))?;
        Ok(NotificationItemView {
            id: db_uuid(&self.id)?,
            kind: self.kind,
            booking_id: db_uuid(&self.booking_id)?,
            match_id: self.match_id.as_deref().map(db_uuid).transpose()?,
            read_at: iso_from_ms_opt(self.read_ms)?,
            created_at: iso_from_ms(self.created_ms)?,
            title,
            message,
            venue_name: self.venue_name.clone(),
            court_name: self.court_name.clone(),
            start_at: iso_from_ms(self.start_ms)?,
            end_at: iso_from_ms(self.end_ms)?,
        })
    }
}

pub async fn list_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<NotificationsListResponse, AppError> {
    let user_str = user_id.to_string();
    let rows: Vec<NotificationRow> = sqlx::query_as(
        r#"SELECT n.id::text AS id,
                  n.type AS kind,
                  n."bookingId"::text AS "bookingId",
                  n."matchId"::text AS "matchId",
                  (EXTRACT(EPOCH FROM n."readAt") * 1000)::bigint AS "readMs",
                  (EXTRACT(EPOCH FROM n."createdAt") * 1000)::bigint AS "createdMs",
                  v.name AS "venueName",
                  c.name AS "courtName",
                  (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint AS "startMs",
                  (EXTRACT(EPOCH FROM b."endAt") * 1000)::bigint AS "endMs"
           FROM "Notification" n
           JOIN "Booking" b ON b.id = n."bookingId"
           JOIN "Court" c ON c.id = b."courtId"
           JOIN "Venue" v ON v.id = c."venueId"
           WHERE n."userId" = $1::text::uuid AND b."endAt" <= '9999-12-31 23:59:59.999+00'
           ORDER BY n."createdAt" DESC, n.id DESC
           LIMIT $2"#,
    )
    .bind(&user_str)
    .bind(LIST_LIMIT)
    .fetch_all(pool)
    .await?;

    let unread_count: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*)::bigint FROM "Notification" n JOIN "Booking" b ON b.id = n."bookingId"
           WHERE n."userId" = $1::text::uuid AND n."readAt" IS NULL
             AND b."endAt" <= '9999-12-31 23:59:59.999+00'"#,
    )
    .bind(&user_str)
    .fetch_one(pool)
    .await?;

    let items = rows
        .iter()
        .map(NotificationRow::view)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(NotificationsListResponse {
        unread_count,
        items,
    })
}

pub async fn mark_as_read(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
    notification_id: Uuid,
) -> Result<NotificationReadResponse, AppError> {
    let notif_str = notification_id.to_string();
    let user_str = user_id.to_string();
    let found: Option<(String, Option<i64>)> = sqlx::query_as(
        r#"SELECT "userId"::text, (EXTRACT(EPOCH FROM "readAt") * 1000)::bigint
           FROM "Notification"
           WHERE id = $1::text::uuid"#,
    )
    .bind(&notif_str)
    .fetch_optional(pool)
    .await?;

    let Some((owner_id, existing_read_ms)) = found else {
        return Err(AppError::not_found(MSG_NOTIFICATION_NOT_FOUND));
    };
    if db_uuid(&owner_id)? != user_id {
        return Err(AppError::not_found(MSG_NOTIFICATION_NOT_FOUND));
    }
    if let Some(read_ms) = existing_read_ms {
        return Ok(NotificationReadResponse {
            id: notification_id,
            read_at: iso_from_ms(read_ms)?,
        });
    }
    let now_ms = instant_ms(clock.now())?;
    let updated_ms: i64 = sqlx::query_scalar(
        r#"UPDATE "Notification"
           SET "readAt" = COALESCE("readAt", to_timestamp($2::bigint::double precision / 1000)::timestamptz(3))
           WHERE id = $1::text::uuid AND "userId" = $3::text::uuid
           RETURNING (EXTRACT(EPOCH FROM "readAt") * 1000)::bigint"#,
    )
    .bind(&notif_str)
    .bind(now_ms)
    .bind(&user_str)
    .fetch_one(pool)
    .await?;

    Ok(NotificationReadResponse {
        id: notification_id,
        read_at: iso_from_ms(updated_ms)?,
    })
}

pub async fn mark_all_as_read(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
) -> Result<NotificationReadAllResponse, AppError> {
    let now_ms = instant_ms(clock.now())?;
    let res = sqlx::query(
        r#"UPDATE "Notification"
           SET "readAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE "userId" = $1::text::uuid AND "readAt" IS NULL"#,
    )
    .bind(user_id.to_string())
    .bind(now_ms)
    .execute(pool)
    .await?;
    Ok(NotificationReadAllResponse {
        count: res.rows_affected() as i64,
    })
}

pub async fn create_notification(
    conn: &mut PgConnection,
    clock: &dyn Clock,
    user_id: &str,
    kind: NotificationType,
    booking_id: &str,
    match_id: Option<&str>,
) -> Result<(), AppError> {
    let now_ms = instant_ms(clock.now())?;
    sqlx::query(
        r#"INSERT INTO "Notification" (id, "userId", type, "bookingId", "matchId", "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3::text::"NotificationType", $4::text::uuid,
                   $5::text::uuid, to_timestamp($6::bigint::double precision / 1000)::timestamptz(3))"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(user_id)
    .bind(kind.as_str())
    .bind(booking_id)
    .bind(match_id)
    .bind(now_ms)
    .execute(conn)
    .await?;
    Ok(())
}
