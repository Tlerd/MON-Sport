use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::is_unique_violation;
use crate::shared::account_input::NewAccount;
use crate::shared::admin_views::StaffView;
use crate::shared::convert::{db_uuid, instant_ms};
use crate::shared::messages::{MSG_STAFF_NOT_FOUND, MSG_STAFF_PHONE_TAKEN, MSG_VENUE_NOT_FOUND};
use crate::shared::user_row::{USER_COLUMNS, UserRow};

pub async fn create_staff(
    state: &AppState,
    venue_id: Uuid,
    owner_id: Uuid,
    input: &NewAccount,
) -> Result<StaffView, AppError> {
    let password_hash = state.auth.passwords.hash(&input.password).await?;
    let now_ms = instant_ms(state.clock.now())?;
    let venue = venue_id.to_string();
    let mut tx = state.db.begin().await?;
    let venue_owner: Option<String> = sqlx::query_scalar(
        r#"SELECT "ownerId"::text FROM "Venue" WHERE id = $1::text::uuid FOR SHARE"#,
    )
    .bind(&venue)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(venue_owner) = venue_owner else {
        return Err(AppError::not_found(MSG_VENUE_NOT_FOUND));
    };
    if db_uuid(&venue_owner)? != owner_id {
        return Err(AppError::not_found(MSG_VENUE_NOT_FOUND));
    }
    let owner_active: Option<i32> = sqlx::query_scalar(
        r#"SELECT 1 FROM "User" WHERE id = $1::text::uuid AND "lockedAt" IS NULL AND "deletedAt" IS NULL FOR SHARE"#,
    )
    .bind(owner_id.to_string())
    .fetch_optional(&mut *tx)
    .await?;
    if owner_active.is_none() {
        return Err(AppError::not_found(MSG_VENUE_NOT_FOUND));
    }
    let sql = format!(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, "staffVenueId", "createdAt")
           VALUES ($1::text::uuid, $2, $3, $4, 'STAFF'::"Role", $5::text::uuid,
                   to_timestamp($6::bigint::double precision / 1000)::timestamptz(3))
           RETURNING {USER_COLUMNS}"#
    );
    let inserted: Result<UserRow, sqlx::Error> = sqlx::query_as(&sql)
        .bind(Uuid::now_v7().to_string())
        .bind(&input.name)
        .bind(&input.phone)
        .bind(password_hash)
        .bind(&venue)
        .bind(now_ms)
        .fetch_one(&mut *tx)
        .await;
    let row = match inserted {
        Ok(row) => row,
        Err(error) if is_unique_violation(&error) => {
            return Err(AppError::conflict_nestjs(MSG_STAFF_PHONE_TAKEN));
        }
        Err(error) => return Err(error.into()),
    };
    tx.commit().await?;
    row.staff_view()
}

pub async fn list_staff(
    pool: &PgPool,
    venue_id: Uuid,
    owner_id: Uuid,
) -> Result<Vec<StaffView>, AppError> {
    let venue = venue_id.to_string();
    let venue_owner: Option<String> =
        sqlx::query_scalar(r#"SELECT "ownerId"::text FROM "Venue" WHERE id = $1::text::uuid"#)
            .bind(&venue)
            .fetch_optional(pool)
            .await?;
    let is_owner = match venue_owner {
        Some(owner) => db_uuid(&owner)? == owner_id,
        None => false,
    };
    if !is_owner {
        return Err(AppError::not_found(MSG_VENUE_NOT_FOUND));
    }
    let sql = format!(
        r#"SELECT {USER_COLUMNS} FROM "User"
           WHERE "staffVenueId" = $1::text::uuid AND role = 'STAFF' AND "deletedAt" IS NULL
           ORDER BY name ASC"#
    );
    let rows: Vec<UserRow> = sqlx::query_as(&sql).bind(&venue).fetch_all(pool).await?;
    rows.iter().map(UserRow::staff_view).collect()
}

pub async fn lock_staff(
    state: &AppState,
    staff_id: Uuid,
    owner_id: Uuid,
) -> Result<StaffView, AppError> {
    let id = staff_id.to_string();
    let now_ms = instant_ms(state.clock.now())?;
    let mut tx = state.db.begin().await?;
    let venue_id: Option<String> = sqlx::query_scalar(
        r#"SELECT "staffVenueId"::text FROM "User"
           WHERE id = $1::text::uuid AND role = 'STAFF' AND "deletedAt" IS NULL"#,
    )
    .bind(&id)
    .fetch_optional(&mut *tx)
    .await?
    .flatten();
    let venue_id = venue_id.ok_or_else(|| AppError::not_found(MSG_STAFF_NOT_FOUND))?;
    let venue_owner: Option<String> = sqlx::query_scalar(
        r#"SELECT "ownerId"::text FROM "Venue" WHERE id = $1::text::uuid FOR SHARE"#,
    )
    .bind(&venue_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(venue_owner) = venue_owner else {
        return Err(AppError::not_found(MSG_STAFF_NOT_FOUND));
    };
    if db_uuid(&venue_owner)? != owner_id {
        return Err(AppError::not_found(MSG_STAFF_NOT_FOUND));
    }
    let sql = format!(
        r#"UPDATE "User"
           SET "lockedAt" = COALESCE("lockedAt", to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)),
               "sessionsValidFrom" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid
             AND "staffVenueId" = $3::text::uuid
             AND role = 'STAFF'
             AND "deletedAt" IS NULL
           RETURNING {USER_COLUMNS}"#
    );
    let row: Option<UserRow> = sqlx::query_as(&sql)
        .bind(&id)
        .bind(now_ms)
        .bind(&venue_id)
        .fetch_optional(&mut *tx)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found(MSG_STAFF_NOT_FOUND))?;
    sqlx::query(r#"DELETE FROM "PushSubscription" WHERE "userId" = $1::text::uuid"#)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    row.staff_view()
}
