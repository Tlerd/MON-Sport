use std::collections::HashMap;

use sqlx::PgConnection;

use crate::error::AppError;

#[derive(Debug, Clone, Copy)]
pub struct Week {
    pub from_ms: i64,
    pub to_ms: i64,
    pub now_ms: i64,
}

pub const FROM: &str = "to_timestamp($1::bigint::double precision / 1000)::timestamptz(3)";
pub const TO: &str = "to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)";
pub const NOW: &str = "to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)";

pub async fn new_users(conn: &mut PgConnection, week: &Week) -> Result<i64, AppError> {
    let sql = format!(
        r#"SELECT COUNT(*)::bigint FROM "User"
           WHERE role = 'USER' AND "deletedAt" IS NULL AND "createdAt" >= {FROM} AND "createdAt" < {TO}"#
    );
    Ok(sqlx::query_scalar(&sql)
        .bind(week.from_ms)
        .bind(week.to_ms)
        .fetch_one(&mut *conn)
        .await?)
}

pub async fn active_users(conn: &mut PgConnection, week: &Week) -> Result<i64, AppError> {
    let sql = format!(
        r#"SELECT COUNT(DISTINCT a."userId")::bigint AS n
           FROM (
             SELECT "createdById" AS "userId" FROM "Booking"
               WHERE "source" = 'APP' AND "createdAt" >= {FROM} AND "createdAt" < {TO}
             UNION
             SELECT "userId" FROM "MatchPlayer"
               WHERE ("status" IN ('ACTIVE', 'LEFT') AND "joinedAt" >= {FROM} AND "joinedAt" < {TO})
                  OR ("status" IN ('PENDING', 'REJECTED') AND "leftAt" >= {FROM} AND "leftAt" < {TO})
             UNION
             SELECT "hostId" AS "userId" FROM "Match"
               WHERE "createdAt" >= {FROM} AND "createdAt" < {TO}
           ) a
           JOIN "User" u ON u."id" = a."userId"
           WHERE u."role" = 'USER'"#
    );
    Ok(sqlx::query_scalar(&sql)
        .bind(week.from_ms)
        .bind(week.to_ms)
        .fetch_one(&mut *conn)
        .await?)
}

pub async fn avg_confirm_minutes(
    conn: &mut PgConnection,
    week: &Week,
) -> Result<Option<f64>, AppError> {
    let sql = format!(
        r#"SELECT (AVG(EXTRACT(EPOCH FROM ("confirmedAt" - "createdAt"))) / 60)::float8 AS minutes
           FROM "Booking"
           WHERE "source" = 'APP' AND "confirmedAt" IS NOT NULL
             AND "createdAt" >= {FROM} AND "createdAt" < {TO}"#
    );
    Ok(sqlx::query_scalar(&sql)
        .bind(week.from_ms)
        .bind(week.to_ms)
        .fetch_one(&mut *conn)
        .await?)
}

async fn count_apps(
    conn: &mut PgConnection,
    week: &Week,
    status_filter: &str,
) -> Result<i64, AppError> {
    let sql = format!(
        r#"SELECT COUNT(*)::bigint FROM "Booking"
           WHERE "source" = 'APP' AND "createdAt" >= {FROM} AND "createdAt" < {TO} AND ({status_filter})"#
    );
    Ok(sqlx::query_scalar(&sql)
        .bind(week.from_ms)
        .bind(week.to_ms)
        .bind(week.now_ms)
        .fetch_one(&mut *conn)
        .await?)
}

fn overdue_filter() -> String {
    format!(r#""status" = 'EXPIRED' OR ("status" = 'PENDING' AND "confirmDeadline" < {NOW})"#)
}

pub async fn count_expired(conn: &mut PgConnection, week: &Week) -> Result<i64, AppError> {
    count_apps(conn, week, &overdue_filter()).await
}

pub async fn count_decided(conn: &mut PgConnection, week: &Week) -> Result<i64, AppError> {
    let filter = format!(
        r#""status" IN ('CONFIRMED', 'REJECTED') OR {}"#,
        overdue_filter()
    );
    count_apps(conn, week, &filter).await
}

pub async fn count_by_venue(
    conn: &mut PgConnection,
    week: &Week,
    matches_only: bool,
) -> Result<HashMap<String, i64>, AppError> {
    let rule = if matches_only {
        format!(
            r#"JOIN "Match" m ON m."bookingId" = b.id
               WHERE b."startAt" >= {FROM} AND b."startAt" < {TO} AND m.status <> 'CANCELLED'
                 AND (b.status IN ('CONFIRMED', 'REJECTED', 'CANCELLED')
                      OR (b.status = 'PENDING' AND (b."confirmDeadline" IS NULL OR b."confirmDeadline" >= {NOW})))"#
        )
    } else {
        format!(r#"WHERE b.status = 'CONFIRMED' AND b."startAt" >= {FROM} AND b."startAt" < {TO}"#)
    };
    let sql = format!(
        r#"SELECT c."venueId"::text, COUNT(*)::bigint
           FROM "Booking" b
           JOIN "Court" c ON c.id = b."courtId"
           {rule}
           GROUP BY c."venueId""#
    );
    let query = sqlx::query_as(&sql).bind(week.from_ms).bind(week.to_ms);
    let query = if matches_only {
        query.bind(week.now_ms)
    } else {
        query
    };
    let rows: Vec<(String, i64)> = query.fetch_all(&mut *conn).await?;
    Ok(rows.into_iter().collect())
}
