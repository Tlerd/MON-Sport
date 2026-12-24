mod data;
mod match_specs;
mod specs;

use std::fmt;

use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, PgConnection};
use time::OffsetDateTime;
use url::Url;
use uuid::Uuid;

use crate::modules::auth::Passwords;
use crate::shared::account::SkillLevel;
use crate::shared::booking::{BookingStatus, Role, Sport};
use crate::shared::booking_time::to_unix_ms;
use crate::shared::match_views::JoinMode;
use crate::shared::messages::LEGAL_DOCS_VERSION;

pub use data::build_demo_data;

#[derive(Debug)]
pub enum SeedError {
    NonLocalDatabase,
    Db(sqlx::Error),
    Hash(String),
    Time(String),
}

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonLocalDatabase => {
                write!(f, "The seed runs only against a database on localhost.")
            }
            Self::Db(err) => write!(f, "Database error: {err}"),
            Self::Hash(msg) => write!(f, "Password hash error: {msg}"),
            Self::Time(msg) => write!(f, "Timestamp out of range: {msg}"),
        }
    }
}

impl std::error::Error for SeedError {}

impl From<sqlx::Error> for SeedError {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err)
    }
}

#[derive(Debug, Clone)]
pub struct SeedUser {
    pub id: Uuid,
    pub name: &'static str,
    pub phone: &'static str,
    pub role: Role,
    pub skill_level: Option<SkillLevel>,
}

#[derive(Debug, Clone)]
pub struct SeedCourt {
    pub id: Uuid,
    pub name: &'static str,
    pub price_normal: i32,
    pub price_peak: i32,
}

#[derive(Debug, Clone)]
pub struct SeedVenue {
    pub id: Uuid,
    pub name: &'static str,
    pub owner_phone: &'static str,
    pub sport: Sport,
    pub courts: Vec<SeedCourt>,
}

#[derive(Debug, Clone)]
pub struct SeedBooking {
    pub id: Uuid,
    pub court_id: Uuid,
    pub start_at: OffsetDateTime,
    pub end_at: OffsetDateTime,
    pub status: BookingStatus,
    pub created_by_id: Uuid,
    pub price_total: i32,
    pub created_at: OffsetDateTime,
    pub confirm_deadline: Option<OffsetDateTime>,
    pub confirmed_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone)]
pub struct SeedMatch {
    pub id: Uuid,
    pub booking_id: Uuid,
    pub host_id: Uuid,
    pub sport: Sport,
    pub capacity: i32,
    pub price_per_slot: i32,
    pub joined_count: i32,
    pub join_mode: JoinMode,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct SeedMatchPlayer {
    pub match_id: Uuid,
    pub user_id: Uuid,
    pub status: &'static str,
    pub joined_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct DemoData {
    pub users: Vec<SeedUser>,
    pub venues: Vec<SeedVenue>,
    pub bookings: Vec<SeedBooking>,
    pub matches: Vec<SeedMatch>,
    pub match_players: Vec<SeedMatchPlayer>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedSummary {
    pub accounts: usize,
    pub venues: usize,
    pub matches: usize,
}

pub fn validate_local_seed_url(url: &str) -> Result<(), SeedError> {
    let Ok(parsed) = Url::parse(url) else {
        return Err(SeedError::NonLocalDatabase);
    };
    if !matches!(parsed.scheme(), "postgres" | "postgresql") {
        return Err(SeedError::NonLocalDatabase);
    }
    if !matches!(parsed.host_str(), Some("localhost" | "127.0.0.1")) {
        return Err(SeedError::NonLocalDatabase);
    }
    if parsed
        .query_pairs()
        .any(|(key, _)| key.eq_ignore_ascii_case("host") || key.eq_ignore_ascii_case("hostaddr"))
    {
        return Err(SeedError::NonLocalDatabase);
    }
    Ok(())
}

fn epoch_ms(at: OffsetDateTime) -> Result<i64, SeedError> {
    i64::try_from(to_unix_ms(at)).map_err(|_| SeedError::Time("epoch ms".into()))
}

fn role_str(role: Role) -> &'static str {
    match role {
        Role::Admin => "ADMIN",
        Role::Owner => "OWNER",
        Role::User => "USER",
        Role::Staff => "STAFF",
    }
}

pub async fn seed_database(
    url: &str,
    password: &str,
    now: OffsetDateTime,
) -> Result<SeedSummary, SeedError> {
    validate_local_seed_url(url)?;
    let password_hash = Passwords::new()
        .hash(password)
        .await
        .map_err(|_| SeedError::Hash("Argon2 hash failed".into()))?;
    let data = build_demo_data(now)?;
    let options = url
        .parse::<PgConnectOptions>()?
        .options([("TimeZone", "UTC")]);
    let mut conn = PgConnection::connect_with(&options).await?;
    let mut tx = conn.begin().await?;

    sqlx::query(r#"TRUNCATE "MatchPlayer", "Match", "Booking", "Court", "Venue", "User" CASCADE"#)
        .execute(&mut *tx)
        .await?;

    let now_ms = epoch_ms(now)?;
    for user in &data.users {
        let is_admin = user.role == Role::Admin;
        let consent_ms = (!is_admin).then_some(now_ms);
        let consent_version = (!is_admin).then_some(LEGAL_DOCS_VERSION);
        sqlx::query(
            r#"INSERT INTO "User" (id, name, phone, "passwordHash", role, "skillLevel", "consentAt", "consentVersion")
               VALUES ($1::text::uuid, $2, $3, $4, $5::text::"Role", $6::text::"SkillLevel", to_timestamp($7::bigint::double precision / 1000)::timestamptz(3), $8)"#,
        )
        .bind(user.id.to_string())
        .bind(user.name)
        .bind(user.phone)
        .bind(&password_hash)
        .bind(role_str(user.role))
        .bind(user.skill_level.map(SkillLevel::as_str))
        .bind(consent_ms)
        .bind(consent_version)
        .execute(&mut *tx)
        .await?;
    }

    for venue in &data.venues {
        let owner = data
            .users
            .iter()
            .find(|u| u.phone == venue.owner_phone)
            .ok_or_else(|| SeedError::Time("owner".into()))?;
        let address = format!("Địa chỉ của {}", venue.name);
        sqlx::query(
            r#"INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt")
               VALUES ($1::text::uuid, $2::text::uuid, $3, $4, $5, 360, 1380)"#,
        )
        .bind(venue.id.to_string())
        .bind(owner.id.to_string())
        .bind(venue.name)
        .bind(address)
        .bind(venue.owner_phone)
        .execute(&mut *tx)
        .await?;

        for court in &venue.courts {
            sqlx::query(
                r#"INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak")
                   VALUES ($1::text::uuid, $2::text::uuid, $3, $4::text::"Sport", $5, $6)"#,
            )
            .bind(court.id.to_string())
            .bind(venue.id.to_string())
            .bind(court.name)
            .bind(venue.sport.as_str())
            .bind(court.price_normal)
            .bind(court.price_peak)
            .execute(&mut *tx)
            .await?;
        }
    }

    for booking in &data.bookings {
        let deadline_ms = booking.confirm_deadline.map(epoch_ms).transpose()?;
        let confirmed_ms = booking.confirmed_at.map(epoch_ms).transpose()?;
        sqlx::query(
            r#"INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal", "confirmDeadline", "confirmedAt", "createdAt")
               VALUES ($1::text::uuid, $2::text::uuid, to_timestamp($3::bigint::double precision / 1000)::timestamptz(3), to_timestamp($4::bigint::double precision / 1000)::timestamptz(3), $5::text::"BookingStatus", 'APP'::"BookingSource", $6::text::uuid, $7, to_timestamp($8::bigint::double precision / 1000)::timestamptz(3), to_timestamp($9::bigint::double precision / 1000)::timestamptz(3), to_timestamp($10::bigint::double precision / 1000)::timestamptz(3))"#,
        )
        .bind(booking.id.to_string())
        .bind(booking.court_id.to_string())
        .bind(epoch_ms(booking.start_at)?)
        .bind(epoch_ms(booking.end_at)?)
        .bind(booking.status.as_str())
        .bind(booking.created_by_id.to_string())
        .bind(booking.price_total)
        .bind(deadline_ms)
        .bind(confirmed_ms)
        .bind(epoch_ms(booking.created_at)?)
        .execute(&mut *tx)
        .await?;
    }

    for m in &data.matches {
        sqlx::query(
            r#"INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount", "joinMode", "createdAt")
               VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, $4::text::"Sport", $5, $6, 'OPEN'::"MatchStatus", $7, $8::text::"JoinMode", to_timestamp($9::bigint::double precision / 1000)::timestamptz(3))"#,
        )
        .bind(m.id.to_string())
        .bind(m.booking_id.to_string())
        .bind(m.host_id.to_string())
        .bind(m.sport.as_str())
        .bind(m.capacity)
        .bind(m.price_per_slot)
        .bind(m.joined_count)
        .bind(m.join_mode.as_str())
        .bind(epoch_ms(m.created_at)?)
        .execute(&mut *tx)
        .await?;
    }

    for player in &data.match_players {
        sqlx::query(
            r#"INSERT INTO "MatchPlayer" ("matchId", "userId", status, "joinedAt")
               VALUES ($1::text::uuid, $2::text::uuid, $3::text::"MatchPlayerStatus", to_timestamp($4::bigint::double precision / 1000)::timestamptz(3))"#,
        )
        .bind(player.match_id.to_string())
        .bind(player.user_id.to_string())
        .bind(player.status)
        .bind(epoch_ms(player.joined_at)?)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(SeedSummary {
        accounts: data.users.len(),
        venues: data.venues.len(),
        matches: data.matches.len(),
    })
}
