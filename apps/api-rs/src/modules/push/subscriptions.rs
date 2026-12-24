use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::AppError;
use crate::modules::database::{Clock, is_deadlock};
use crate::shared::convert::instant_ms;
use crate::shared::messages::MSG_BUSY;
use crate::shared::push::PushSubscribeRequest;

pub const MAX_SUBSCRIPTIONS: i64 = 5;
const ATTEMPTS: u32 = 3;

enum SaveError {
    OwnerChanged,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for SaveError {
    fn from(error: sqlx::Error) -> Self {
        Self::Db(error)
    }
}

async fn owner_of(conn: &mut PgConnection, endpoint: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(r#"SELECT "userId"::text FROM "PushSubscription" WHERE endpoint = $1"#)
        .bind(endpoint)
        .fetch_optional(conn)
        .await
}

async fn save(
    pool: &PgPool,
    now_ms: i64,
    user_id: &str,
    input: &PushSubscribeRequest,
) -> Result<bool, SaveError> {
    let mut tx = pool.begin().await?;
    let mut wanted = vec![user_id.to_owned()];
    if let Some(owner) = owner_of(&mut tx, &input.endpoint).await?
        && owner != user_id
    {
        wanted.push(owner);
    }
    wanted.sort();
    sqlx::query(
        r#"SELECT 1 FROM "User" WHERE id = ANY($1::text[]::uuid[]) ORDER BY id FOR NO KEY UPDATE"#,
    )
    .bind(&wanted)
    .execute(&mut *tx)
    .await?;
    if let Some(after) = owner_of(&mut tx, &input.endpoint).await?
        && !wanted.contains(&after)
    {
        return Err(SaveError::OwnerChanged);
    }
    let created: bool = sqlx::query_scalar(
        r#"INSERT INTO "PushSubscription" (id, "userId", endpoint, p256dh, auth, "createdAt")
           VALUES ($1::text::uuid, $2::text::uuid, $3, $4, $5, to_timestamp($6::bigint::double precision / 1000)::timestamptz(3))
           ON CONFLICT (endpoint) DO UPDATE SET
             "userId" = EXCLUDED."userId",
             p256dh = EXCLUDED.p256dh,
             auth = EXCLUDED.auth,
             "createdAt" = CASE WHEN "PushSubscription"."userId" <> EXCLUDED."userId" THEN EXCLUDED."createdAt" ELSE "PushSubscription"."createdAt" END
           RETURNING (xmax = 0)"#,
    )
    .bind(Uuid::now_v7().to_string())
    .bind(user_id)
    .bind(&input.endpoint)
    .bind(&input.p256dh)
    .bind(&input.auth)
    .bind(now_ms)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        r#"DELETE FROM "PushSubscription" WHERE id IN (
             SELECT id FROM "PushSubscription" WHERE "userId" = $1::text::uuid
             ORDER BY "createdAt" DESC, id DESC OFFSET $2)"#,
    )
    .bind(user_id)
    .bind(MAX_SUBSCRIPTIONS)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(created)
}

pub async fn subscribe(
    pool: &PgPool,
    clock: &dyn Clock,
    user_id: Uuid,
    input: &PushSubscribeRequest,
) -> Result<bool, AppError> {
    let now_ms = instant_ms(clock.now())?;
    let user = user_id.to_string();
    let mut attempt = 1;
    loop {
        match save(pool, now_ms, &user, input).await {
            Ok(created) => return Ok(created),
            Err(SaveError::Db(error)) if !is_deadlock(&error) => return Err(error.into()),
            Err(_) if attempt < ATTEMPTS => attempt += 1,
            Err(_) => return Err(AppError::conflict_nestjs(MSG_BUSY)),
        }
    }
}

pub async fn unsubscribe(pool: &PgPool, user_id: Uuid, endpoint: &str) -> Result<(), AppError> {
    sqlx::query(
        r#"DELETE FROM "PushSubscription" WHERE "userId" = $1::text::uuid AND endpoint = $2"#,
    )
    .bind(user_id.to_string())
    .bind(endpoint)
    .execute(pool)
    .await?;
    Ok(())
}
