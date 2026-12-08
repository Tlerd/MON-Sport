use std::collections::HashMap;

use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;

use crate::error::AppError;
use crate::shared::admin_views::{Accounts, AdminStatsView, VenueStat};
use crate::shared::booking::Role;
use crate::shared::booking_time::{vn_date_string, vn_week_range};
use crate::shared::convert::{db_uuid, instant_ms};
use crate::shared::messages::MSG_STATS_QUERY;

use super::stats_queries::{
    Week, active_users, avg_confirm_minutes, count_by_venue, count_decided, count_expired,
    new_users,
};

pub fn expiry_rate(expired: i64, decided: i64) -> f64 {
    if decided == 0 {
        return 0.0;
    }
    let ratio = expired as f64 / decided as f64;
    if (ratio * 32.0).rem_euclid(2.0) == 1.0 {
        return (ratio * 10_000.0).ceil() / 10_000.0;
    }
    format!("{ratio:.4}").parse().unwrap_or(ratio)
}

fn round_minutes(minutes: f64) -> i64 {
    (minutes + 0.5).floor().max(0.0) as i64
}

async fn account_counts(conn: &mut PgConnection) -> Result<Accounts, AppError> {
    let rows: Vec<(Role, i64)> = sqlx::query_as(
        r#"SELECT role, COUNT(*)::bigint FROM "User" WHERE "deletedAt" IS NULL GROUP BY role"#,
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut accounts = Accounts::default();
    for (role, count) in rows {
        match role {
            Role::Admin => accounts.admin = count,
            Role::Owner => accounts.owner = count,
            Role::User => accounts.user = count,
            Role::Staff => accounts.staff = count,
        }
    }
    Ok(accounts)
}

pub async fn build(
    pool: &PgPool,
    now: OffsetDateTime,
    date: Option<String>,
) -> Result<AdminStatsView, AppError> {
    let invalid = || AppError::bad_request(MSG_STATS_QUERY);
    let day = match date {
        Some(day) => day,
        None => vn_date_string(now).ok_or_else(invalid)?,
    };
    let range = vn_week_range(&day).ok_or_else(invalid)?;
    let week = Week {
        from_ms: instant_ms(range.from)?,
        to_ms: instant_ms(range.to)?,
        now_ms: instant_ms(now)?,
    };
    let mut conn = pool.acquire().await?;
    let accounts = account_counts(&mut conn).await?;
    let new_users = new_users(&mut conn, &week).await?;
    let active_users = active_users(&mut conn, &week).await?;
    let minutes = avg_confirm_minutes(&mut conn, &week).await?;
    let expired = count_expired(&mut conn, &week).await?;
    let decided = count_decided(&mut conn, &week).await?;
    let venues: Vec<(String, String)> =
        sqlx::query_as(r#"SELECT id::text, name FROM "Venue" ORDER BY name ASC, id ASC"#)
            .fetch_all(&mut *conn)
            .await?;
    let bookings: HashMap<String, i64> = count_by_venue(&mut conn, &week, false).await?;
    let matches: HashMap<String, i64> = count_by_venue(&mut conn, &week, true).await?;
    let mut stats = Vec::with_capacity(venues.len());
    for (id, name) in venues {
        stats.push(VenueStat {
            venue_id: db_uuid(&id)?,
            venue_name: name,
            booking_count: bookings.get(&id).copied().unwrap_or(0),
            match_count: matches.get(&id).copied().unwrap_or(0),
        });
    }
    Ok(AdminStatsView {
        date: day,
        week_start: range.week_start,
        week_end: range.week_end,
        accounts,
        new_users,
        active_users,
        avg_confirm_minutes: minutes.map(round_minutes),
        expiry_rate: expiry_rate(expired, decided),
        venues: stats,
    })
}
