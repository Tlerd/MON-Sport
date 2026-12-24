use std::borrow::Cow;
use std::collections::HashSet;

use sqlx::migrate::{Migrate, MigrateError, Migrator};
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, PgConnection, Row};

pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
pub const MIGRATE_LOCK_ID: i64 = 0x6d6f_6e73_706f_7274;

pub async fn migrate_database(url: &str) -> Result<(), MigrateError> {
    let options = url
        .parse::<PgConnectOptions>()?
        .options([("TimeZone", "UTC")]);
    let mut conn = PgConnection::connect_with(&options).await?;
    migrate_connection(&mut conn).await
}

pub async fn migrate_connection(conn: &mut PgConnection) -> Result<(), MigrateError> {
    sqlx::query("SELECT pg_advisory_lock($1)")
        .bind(MIGRATE_LOCK_ID)
        .execute(&mut *conn)
        .await?;
    let outcome = run_locked(conn).await;
    let unlock = sqlx::query("SELECT pg_advisory_unlock($1)")
        .bind(MIGRATE_LOCK_ID)
        .execute(&mut *conn)
        .await;
    outcome?;
    unlock?;
    Ok(())
}

async fn run_locked(conn: &mut PgConnection) -> Result<(), MigrateError> {
    baseline_prisma_migrations(conn).await?;
    let mut migrator = Migrator {
        migrations: Cow::Borrowed(MIGRATOR.migrations.as_ref()),
        ignore_missing: MIGRATOR.ignore_missing,
        locking: MIGRATOR.locking,
        no_tx: MIGRATOR.no_tx,
    };
    migrator.set_ignore_missing(true);
    migrator.run_direct(conn).await
}

async fn baseline_prisma_migrations(conn: &mut PgConnection) -> Result<(), MigrateError> {
    let has_prisma: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.tables WHERE table_schema = current_schema() AND table_name = '_prisma_migrations')",
    )
    .fetch_one(&mut *conn)
    .await?;
    if !has_prisma {
        return Ok(());
    }
    let unfinished: Option<String> = sqlx::query_scalar(
        "SELECT migration_name FROM _prisma_migrations WHERE finished_at IS NULL AND rolled_back_at IS NULL LIMIT 1",
    )
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(name) = unfinished {
        return Err(MigrateError::Source(
            format!("_prisma_migrations has unfinished migration: {name}").into(),
        ));
    }
    conn.ensure_migrations_table().await?;
    let rows = sqlx::query(
        "SELECT migration_name FROM _prisma_migrations WHERE finished_at IS NOT NULL AND rolled_back_at IS NULL",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut applied_versions = HashSet::new();
    for row in rows {
        let name: String = row.try_get("migration_name")?;
        if let Some(version) = name.split('_').next().and_then(|v| v.parse::<i64>().ok()) {
            applied_versions.insert(version);
        }
    }
    if applied_versions.is_empty() {
        return Ok(());
    }
    let mut tx = conn.begin().await?;
    for migration in MIGRATOR.iter() {
        if applied_versions.contains(&migration.version) {
            sqlx::query(
                "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
                 VALUES ($1, $2, TRUE, $3, 0)
                 ON CONFLICT (version) DO NOTHING",
            )
            .bind(migration.version)
            .bind(migration.description.as_ref())
            .bind(migration.checksum.as_ref())
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}
