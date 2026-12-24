mod common;

use std::time::Duration;

use common::{TestResult, db_url};
use monsport_api::modules::database::{MIGRATE_LOCK_ID, MIGRATOR, migrate_database};
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, Executor, PgConnection, Postgres};
use url::Url;
use uuid::Uuid;

struct TempDb {
    url: String,
}

impl TempDb {
    async fn create() -> TestResult<Self> {
        let mut parsed = Url::parse(&db_url())?;
        let name = format!("monsport_mig_{}", Uuid::new_v4().simple());
        parsed.set_path(&format!("/{name}"));
        let url = parsed.to_string();
        Postgres::create_database(&url).await?;
        Ok(Self { url })
    }

    async fn connect(&self) -> TestResult<PgConnection> {
        let options = self
            .url
            .parse::<PgConnectOptions>()?
            .options([("TimeZone", "UTC")]);
        Ok(PgConnection::connect_with(&options).await?)
    }

    async fn drop(self) -> TestResult {
        Postgres::force_drop_database(&self.url).await?;
        Ok(())
    }
}

async fn create_prisma_table(conn: &mut PgConnection) -> TestResult {
    conn.execute(
        r#"CREATE TABLE "_prisma_migrations" (
            id VARCHAR(36) PRIMARY KEY,
            checksum VARCHAR(64) NOT NULL,
            finished_at TIMESTAMPTZ,
            migration_name VARCHAR(255) NOT NULL,
            logs TEXT,
            rolled_back_at TIMESTAMPTZ,
            started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            applied_steps_count INTEGER NOT NULL DEFAULT 0
        )"#,
    )
    .await?;
    Ok(())
}

async fn apply_prisma_migration(
    conn: &mut PgConnection,
    migration: &sqlx::migrate::Migration,
) -> TestResult {
    let mut tx = conn.begin().await?;
    tx.execute(&*migration.sql).await?;
    let name = format!(
        "{}_{}",
        migration.version,
        migration.description.replace(' ', "_")
    );
    sqlx::query(
        r#"INSERT INTO "_prisma_migrations" (id, checksum, finished_at, migration_name, applied_steps_count)
           VALUES ($1, '0', now(), $2, 1)"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(name)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

#[tokio::test]
async fn fresh_database_receives_all_migrations_and_is_idempotent() -> TestResult {
    let db = TempDb::create().await?;
    let run = async {
        migrate_database(&db.url).await?;
        migrate_database(&db.url).await?;
        let mut conn = db.connect().await?;
        let applied: i64 =
            sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success = true")
                .fetch_one(&mut conn)
                .await?;
        assert_eq!(applied, i64::try_from(MIGRATOR.migrations.len())?);
        assert_eq!(applied, 19);

        let tables: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM information_schema.tables
             WHERE table_schema = 'public'
               AND table_name IN ('User', 'Venue', 'Court', 'Booking', 'Match', 'MatchPlayer', 'Notification', 'PushSubscription', 'OAuthConnection', 'AuthEvent', 'DataRequest')",
        )
        .fetch_one(&mut conn)
        .await?;
        assert_eq!(tables, 11);

        let triggers: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_trigger WHERE tgname IN ('Match_notify_lobby', 'Notification_notify_push', 'AuthEvent_append_only', 'DataRequest_append_only')",
        )
        .fetch_one(&mut conn)
        .await?;
        assert_eq!(triggers, 4);
        Ok(())
    }
    .await;
    let dropped = db.drop().await;
    run.and(dropped)
}

#[tokio::test]
async fn fully_migrated_prisma_database_does_not_rerun_migrations() -> TestResult {
    let db = TempDb::create().await?;
    let run = async {
        let mut conn = db.connect().await?;
        create_prisma_table(&mut conn).await?;
        for migration in MIGRATOR.iter() {
            apply_prisma_migration(&mut conn, migration).await?;
        }
        drop(conn);

        migrate_database(&db.url).await?;
        migrate_database(&db.url).await?;

        let mut conn = db.connect().await?;
        let (total, zero_exec): (i64, i64) = sqlx::query_as(
            "SELECT count(*), count(*) FILTER (WHERE execution_time = 0)
             FROM _sqlx_migrations WHERE success = true",
        )
        .fetch_one(&mut conn)
        .await?;
        assert_eq!(total, i64::try_from(MIGRATOR.migrations.len())?);
        assert_eq!(zero_exec, total);
        Ok(())
    }
    .await;
    let dropped = db.drop().await;
    run.and(dropped)
}

#[tokio::test]
async fn partly_migrated_prisma_database_applies_remaining_migrations_only() -> TestResult {
    let db = TempDb::create().await?;
    let run = async {
        let split = 10_usize;
        let mut conn = db.connect().await?;
        create_prisma_table(&mut conn).await?;
        for migration in MIGRATOR.iter().take(split) {
            apply_prisma_migration(&mut conn, migration).await?;
        }
        if let Some(rolled_back) = MIGRATOR.iter().nth(split) {
            let name = format!(
                "{}_{}",
                rolled_back.version,
                rolled_back.description.replace(' ', "_")
            );
            sqlx::query(
                r#"INSERT INTO "_prisma_migrations" (id, checksum, finished_at, rolled_back_at, migration_name, applied_steps_count)
                   VALUES ($1, '0', now(), now(), $2, 0)"#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(name)
            .execute(&mut conn)
            .await?;
        }
        drop(conn);

        migrate_database(&db.url).await?;
        migrate_database(&db.url).await?;

        let mut conn = db.connect().await?;
        let (total, baselined, executed): (i64, i64, i64) = sqlx::query_as(
            "SELECT count(*),
                    count(*) FILTER (WHERE execution_time = 0),
                    count(*) FILTER (WHERE execution_time > 0)
             FROM _sqlx_migrations WHERE success = true",
        )
        .fetch_one(&mut conn)
        .await?;
        assert_eq!(total, i64::try_from(MIGRATOR.migrations.len())?);
        assert_eq!(baselined, i64::try_from(split)?);
        assert_eq!(executed, total - baselined);

        let has_consent_version: bool = sqlx::query_scalar(
            r#"SELECT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'User' AND column_name = 'consentVersion')"#,
        )
        .fetch_one(&mut conn)
        .await?;
        assert!(has_consent_version);
        Ok(())
    }
    .await;
    let dropped = db.drop().await;
    run.and(dropped)
}

#[tokio::test]
async fn migration_waits_for_postgres_advisory_lock() -> TestResult {
    let db = TempDb::create().await?;
    let run = async {
        let mut blocker = db.connect().await?;
        sqlx::query("SELECT pg_advisory_lock($1)")
            .bind(MIGRATE_LOCK_ID)
            .execute(&mut blocker)
            .await?;

        let url = db.url.clone();
        let mut handle = tokio::spawn(async move { migrate_database(&url).await });

        let early = tokio::time::timeout(Duration::from_millis(150), &mut handle).await;
        assert!(
            early.is_err(),
            "migration must block while advisory lock is held"
        );

        sqlx::query("SELECT pg_advisory_unlock($1)")
            .bind(MIGRATE_LOCK_ID)
            .execute(&mut blocker)
            .await?;
        drop(blocker);

        handle.await??;

        let mut conn = db.connect().await?;
        let applied: i64 =
            sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success = true")
                .fetch_one(&mut conn)
                .await?;
        assert_eq!(applied, i64::try_from(MIGRATOR.migrations.len())?);
        Ok(())
    }
    .await;
    let dropped = db.drop().await;
    run.and(dropped)
}

#[tokio::test]
async fn ac_unfinished_prisma_migration_stops_with_error() -> TestResult {
    let db = TempDb::create().await?;
    let run = async {
        let mut conn = db.connect().await?;
        create_prisma_table(&mut conn).await?;
        let mut iter = MIGRATOR.iter();
        if let Some(first) = iter.next() {
            apply_prisma_migration(&mut conn, first).await?;
        }
        if let Some(second) = iter.next() {
            let name = format!(
                "{}_{}",
                second.version,
                second.description.replace(' ', "_")
            );
            sqlx::query(
                r#"INSERT INTO "_prisma_migrations" (id, checksum, finished_at, rolled_back_at, migration_name, applied_steps_count)
                   VALUES ($1, '0', NULL, NULL, $2, 0)"#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(name)
            .execute(&mut conn)
            .await?;
        }
        drop(conn);

        assert!(migrate_database(&db.url).await.is_err());

        let mut conn = db.connect().await?;
        let has_sqlx_table: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM information_schema.tables WHERE table_schema = current_schema() AND table_name = '_sqlx_migrations')",
        )
        .fetch_one(&mut conn)
        .await?;
        assert!(!has_sqlx_table);
        Ok(())
    }
    .await;
    let dropped = db.drop().await;
    run.and(dropped)
}

#[tokio::test]
async fn ac_unknown_applied_migration_version_is_ignored() -> TestResult {
    let db = TempDb::create().await?;
    let run = async {
        migrate_database(&db.url).await?;
        let mut conn = db.connect().await?;
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES ($1, 'future_migration', TRUE, $2, 1)",
        )
        .bind(20990101000000_i64)
        .bind(&[1_u8, 2, 3, 4][..])
        .execute(&mut conn)
        .await?;
        drop(conn);

        migrate_database(&db.url).await?;

        let mut conn = db.connect().await?;
        let total: i64 =
            sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success = true")
                .fetch_one(&mut conn)
                .await?;
        assert_eq!(total, i64::try_from(MIGRATOR.migrations.len())? + 1);
        Ok(())
    }
    .await;
    let dropped = db.drop().await;
    run.and(dropped)
}

#[tokio::test]
async fn ac_migration_20261224100000_is_idempotent() -> TestResult {
    let db = TempDb::create().await?;
    let run = async {
        migrate_database(&db.url).await?;
        let migration = MIGRATOR
            .iter()
            .find(|m| m.version == 20261224100000)
            .ok_or("missing 20261224100000 migration")?;
        let mut conn = db.connect().await?;
        let mut tx = conn.begin().await?;
        tx.execute(&*migration.sql).await?;
        tx.commit().await?;

        let has_col: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'AuthEvent' AND column_name = 'sessionIssuedAt')",
        )
        .fetch_one(&mut conn)
        .await?;
        assert!(has_col);

        let has_refresh_table: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM information_schema.tables WHERE table_schema = 'public' AND table_name = 'OAuthRefreshToken')",
        )
        .fetch_one(&mut conn)
        .await?;
        assert!(has_refresh_table);
        Ok(())
    }
    .await;
    let dropped = db.drop().await;
    run.and(dropped)
}
