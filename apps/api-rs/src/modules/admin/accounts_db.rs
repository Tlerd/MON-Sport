use sqlx::PgPool;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::database::is_unique_violation;
use crate::shared::account_input::NewAccount;
use crate::shared::admin_views::AccountView;
use crate::shared::booking::Role;
use crate::shared::messages::{MSG_ACCOUNT_NOT_FOUND, MSG_PHONE_TAKEN};
use crate::shared::user_row::{USER_COLUMNS, UserRow};

use super::staff_cascade::cascade_lock_staff;

pub async fn create_owner(
    state: &AppState,
    input: &NewAccount,
    now_ms: i64,
    id: uuid::Uuid,
) -> Result<AccountView, AppError> {
    let password_hash = state.auth.passwords.hash(&input.password).await?;
    let sql = format!(
        r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, "createdAt")
           VALUES ($1::text::uuid, $2, $3, $4, 'OWNER'::"Role",
                   to_timestamp($5::bigint::double precision / 1000)::timestamptz(3))
           RETURNING {USER_COLUMNS}"#
    );
    let inserted: Result<UserRow, sqlx::Error> = sqlx::query_as(&sql)
        .bind(id.to_string())
        .bind(&input.name)
        .bind(&input.phone)
        .bind(password_hash)
        .bind(now_ms)
        .fetch_one(&state.db)
        .await;
    match inserted {
        Ok(row) => row.account_view(),
        Err(error) if is_unique_violation(&error) => {
            Err(AppError::conflict_nestjs(MSG_PHONE_TAKEN))
        }
        Err(error) => Err(error.into()),
    }
}

pub async fn list_owners(pool: &PgPool) -> Result<Vec<AccountView>, AppError> {
    let sql = format!(
        r#"SELECT {USER_COLUMNS} FROM "User"
           WHERE role = 'OWNER' AND "deletedAt" IS NULL ORDER BY name ASC"#
    );
    let rows: Vec<UserRow> = sqlx::query_as(&sql).fetch_all(pool).await?;
    rows.iter().map(UserRow::account_view).collect()
}

pub async fn find_by_phone(pool: &PgPool, phone: &str) -> Result<Vec<AccountView>, AppError> {
    let sql = format!(r#"SELECT {USER_COLUMNS} FROM "User" WHERE phone = $1"#);
    let row: Option<UserRow> = sqlx::query_as(&sql)
        .bind(phone)
        .fetch_optional(pool)
        .await?;
    match row {
        Some(user) if !user.deleted => Ok(vec![user.account_view()?]),
        _ => Ok(Vec::new()),
    }
}

pub async fn lock_account(pool: &PgPool, id: &str, now_ms: i64) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"UPDATE "User"
           SET "lockedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid AND "lockedAt" IS NULL AND "deletedAt" IS NULL AND role <> 'ADMIN'"#,
    )
    .bind(id)
    .bind(now_ms)
    .execute(&mut *tx)
    .await?;
    let target: Option<Role> =
        sqlx::query_scalar(r#"SELECT role FROM "User" WHERE id = $1::text::uuid"#)
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    if target == Some(Role::Owner) {
        let venue_ids: Vec<String> =
            sqlx::query_scalar(r#"SELECT id::text FROM "Venue" WHERE "ownerId" = $1::text::uuid"#)
                .bind(id)
                .fetch_all(&mut *tx)
                .await?;
        if !venue_ids.is_empty() {
            cascade_lock_staff(&mut tx, &venue_ids, now_ms).await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

pub async fn unlock_account(pool: &PgPool, id: &str, now_ms: i64) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let updated = sqlx::query(
        r#"UPDATE "User"
           SET "lockedAt" = NULL,
               "sessionsValidFrom" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE id = $1::text::uuid AND "deletedAt" IS NULL AND "lockedAt" IS NOT NULL"#,
    )
    .bind(id)
    .bind(now_ms)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() > 0 {
        sqlx::query(r#"DELETE FROM "PushSubscription" WHERE "userId" = $1::text::uuid"#)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn load_account(pool: &PgPool, id: &str) -> Result<UserRow, AppError> {
    let sql = format!(r#"SELECT {USER_COLUMNS} FROM "User" WHERE id = $1::text::uuid"#);
    let row: Option<UserRow> = sqlx::query_as(&sql).bind(id).fetch_optional(pool).await?;
    match row {
        Some(user) if !user.deleted => Ok(user),
        _ => Err(AppError::not_found(MSG_ACCOUNT_NOT_FOUND)),
    }
}
