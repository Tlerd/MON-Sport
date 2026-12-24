use sqlx::PgPool;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use crate::modules::bookings::store::{ExpireBy, FinishBy, expire_bookings, finish_past_matches};
use crate::modules::database::retry_on_deadlock;
use crate::shared::booking::Sport;
use crate::shared::booking_time::{DAY_MS, start_of_day_vn, to_unix_ms};
use crate::shared::convert::instant_ms;
use crate::shared::match_input::LobbyQuery;
use crate::shared::match_views::{MatchDetailView, MatchView};
use crate::shared::messages::{MSG_BUSY, MSG_INVALID};

use super::rows::{MatchRow, booking_of_match, load_detail, match_sql, sync_by_booking};

async fn sync_scope(
    pool: &PgPool,
    expire: ExpireBy,
    finish: FinishBy,
    id: &str,
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    let mut conn = pool.acquire().await?;
    expire_bookings(&mut conn, expire, id, now_ms).await?;
    finish_past_matches(&mut conn, finish, id, now_ms).await
}

pub async fn list(state: &AppState, query: &LobbyQuery) -> Result<Vec<MatchView>, AppError> {
    let now = state.clock.now();
    let now_ms = instant_ms(now)?;
    let mut from_ms = None;
    let mut until_ms = None;
    if let Some(date) = &query.date {
        let start = start_of_day_vn(date).ok_or_else(|| AppError::bad_request(MSG_INVALID))?;
        let day_start = to_unix_ms(start);
        let day_end = day_start + DAY_MS;
        if day_end <= i128::from(now_ms) {
            return Ok(Vec::new());
        }
        from_ms = (day_start > i128::from(now_ms)).then_some(day_start as i64);
        until_ms = Some(day_end as i64);
    }
    retry_on_deadlock(
        || sync_scope(&state.db, ExpireBy::Lobby, FinishBy::Lobby, "", now_ms),
        Some(MSG_BUSY),
    )
    .await?;
    let sql = match_sql(
        r#"WHERE m.status = 'OPEN'
             AND ($1::text IS NULL OR m.sport = $1::text::"Sport")
             AND ($2::text IS NULL OR u."skillLevel" = $2::text::"SkillLevel")
             AND b.status IN ('PENDING', 'CONFIRMED')
             AND b."startAt" > to_timestamp($3::bigint::double precision / 1000)::timestamptz(3)
             AND ($4::bigint IS NULL OR b."startAt" >= to_timestamp($4::bigint::double precision / 1000)::timestamptz(3))
             AND ($5::bigint IS NULL OR b."startAt" < to_timestamp($5::bigint::double precision / 1000)::timestamptz(3))
             AND b."endAt" <= '9999-12-31 23:59:59.999+00'
           ORDER BY b."startAt" ASC, m.id ASC"#,
    );
    let rows: Vec<MatchRow> = sqlx::query_as(&sql)
        .bind(query.sport.map(Sport::as_str))
        .bind(query.level.map(|level| level.as_str()))
        .bind(now_ms)
        .bind(from_ms)
        .bind(until_ms)
        .fetch_all(&state.db)
        .await?;
    rows.iter().map(MatchRow::view).collect()
}

pub async fn joined(state: &AppState, user_id: Uuid) -> Result<Vec<MatchView>, AppError> {
    let now_ms = instant_ms(state.clock.now())?;
    let user = user_id.to_string();
    retry_on_deadlock(
        || sync_scope(&state.db, ExpireBy::Player, FinishBy::Player, &user, now_ms),
        Some(MSG_BUSY),
    )
    .await?;
    let sql = match_sql(
        r#"WHERE EXISTS (SELECT 1 FROM "MatchPlayer" mp WHERE mp."matchId" = m.id
               AND mp."userId" = $1::text::uuid AND mp.status = 'ACTIVE')
             AND b."endAt" <= '9999-12-31 23:59:59.999+00'
           ORDER BY b."startAt" DESC, m.id DESC"#,
    );
    let rows: Vec<MatchRow> = sqlx::query_as(&sql)
        .bind(&user)
        .fetch_all(&state.db)
        .await?;
    rows.iter().map(MatchRow::view).collect()
}

pub async fn detail(
    state: &AppState,
    user_id: Uuid,
    match_id: Uuid,
) -> Result<MatchDetailView, AppError> {
    let id = match_id.to_string();
    let (booking_id, _) = booking_of_match(&state.db, &id).await?;
    let now_ms = instant_ms(state.clock.now())?;
    sync_by_booking(&state.db, &booking_id, now_ms).await?;
    let mut conn = state.db.acquire().await?;
    load_detail(&mut conn, &id, user_id)
        .await?
        .view(user_id, now_ms)
}
