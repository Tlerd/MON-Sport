use sqlx::PgConnection;

#[derive(Debug, Clone, Copy)]
pub enum ExpireBy {
    Booking,
    Court,
    Creator,
    Venue,
    Owner,
    Lobby,
    Player,
}

impl ExpireBy {
    fn filter(self) -> &'static str {
        match self {
            Self::Booking => "id = $1::text::uuid",
            Self::Court => r#""courtId" = $1::text::uuid"#,
            Self::Creator => r#""createdById" = $1::text::uuid"#,
            Self::Lobby => {
                r#"$1::text IS NOT NULL AND id IN (SELECT "bookingId" FROM "Match" WHERE status IN ('OPEN', 'FULL'))"#
            }
            Self::Player => {
                r#"id IN (SELECT m."bookingId" FROM "Match" m JOIN "MatchPlayer" mp ON mp."matchId" = m.id WHERE mp."userId" = $1::text::uuid AND mp.status = 'ACTIVE')"#
            }
            Self::Venue => {
                r#""courtId" IN (SELECT c.id FROM "Court" c WHERE c."venueId" = $1::text::uuid)"#
            }
            Self::Owner => {
                r#""courtId" IN (SELECT c.id FROM "Court" c JOIN "Venue" v ON v.id = c."venueId" WHERE v."ownerId" = $1::text::uuid)"#
            }
        }
    }
}

pub async fn expire_bookings(
    conn: &mut PgConnection,
    by: ExpireBy,
    id: &str,
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    let sql = format!(
        r#"WITH expired AS (
             UPDATE "Booking" SET status = 'EXPIRED'
             WHERE id IN (
               SELECT id FROM "Booking" WHERE {} AND status = 'PENDING'
                 AND "confirmDeadline" < to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
               ORDER BY id FOR UPDATE
             )
             RETURNING id
           )
           UPDATE "Match" SET status = 'CANCELLED'
           WHERE id IN (
             SELECT m.id FROM "Match" m
             WHERE m."bookingId" IN (SELECT id FROM expired) AND m.status IN ('OPEN', 'FULL')
             ORDER BY m.id FOR UPDATE
           )"#,
        by.filter()
    );
    sqlx::query(&sql)
        .bind(id)
        .bind(now_ms)
        .execute(conn)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub enum FinishBy {
    Creator,
    Booking,
    Lobby,
    Player,
}

impl FinishBy {
    fn filter(self) -> &'static str {
        match self {
            Self::Creator => r#"b."createdById" = $1::text::uuid"#,
            Self::Booking => "b.id = $1::text::uuid",
            Self::Lobby => "$1::text IS NOT NULL",
            Self::Player => {
                r#"m.id IN (SELECT "matchId" FROM "MatchPlayer" WHERE "userId" = $1::text::uuid AND status = 'ACTIVE')"#
            }
        }
    }
}

pub async fn finish_past_matches(
    conn: &mut PgConnection,
    by: FinishBy,
    id: &str,
    now_ms: i64,
) -> Result<(), sqlx::Error> {
    let sql = format!(
        r#"UPDATE "Match" SET status = 'FINISHED'
           WHERE id IN (
             SELECT m.id FROM "Match" m
             JOIN "Booking" b ON b.id = m."bookingId"
             WHERE {} AND b.status = 'CONFIRMED'
               AND b."endAt" <= to_timestamp($2::bigint::double precision / 1000)::timestamptz(3)
               AND m.status IN ('OPEN', 'FULL')
             ORDER BY m.id FOR UPDATE
           )"#,
        by.filter()
    );
    sqlx::query(&sql)
        .bind(id)
        .bind(now_ms)
        .execute(conn)
        .await?;
    Ok(())
}
