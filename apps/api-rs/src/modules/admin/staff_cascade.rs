use sqlx::PgConnection;

pub async fn cascade_lock_staff(
    conn: &mut PgConnection,
    venue_ids: &[String],
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"UPDATE "User"
           SET "lockedAt" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3),
               "sessionsValidFrom" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE "staffVenueId" = ANY($1::text[]::uuid[])
             AND role = 'STAFF' AND "deletedAt" IS NULL AND "lockedAt" IS NULL"#,
    )
    .bind(venue_ids)
    .bind(now_ms)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        r#"UPDATE "User"
           SET "sessionsValidFrom" = to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
           WHERE "staffVenueId" = ANY($1::text[]::uuid[])
             AND role = 'STAFF' AND "deletedAt" IS NULL AND "lockedAt" IS NOT NULL"#,
    )
    .bind(venue_ids)
    .bind(now_ms)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        r#"DELETE FROM "PushSubscription"
           WHERE "userId" IN (
               SELECT id FROM "User"
               WHERE "staffVenueId" = ANY($1::text[]::uuid[])
                 AND role = 'STAFF' AND "deletedAt" IS NULL
           )"#,
    )
    .bind(venue_ids)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
