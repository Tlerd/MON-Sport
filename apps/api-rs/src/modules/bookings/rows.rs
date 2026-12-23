use sqlx::{FromRow, PgConnection};

use crate::error::AppError;
use crate::modules::venues::owner_service::VenueScope;
use crate::shared::booking::{BookingSource, BookingStatus, Sport};
use crate::shared::booking_views::{
    BookingCustomer, BookingView, MatchStatus, MatchSummary, MyBookingView, OwnerBookingView,
};
use crate::shared::convert::{db_uuid, iso_from_ms, iso_from_ms_opt};

pub const BOOKING_COLUMNS: &str = r#"b.id::text AS id, b."courtId"::text AS "courtId", b."seriesId"::text AS "seriesId",
    (EXTRACT(EPOCH FROM b."startAt") * 1000)::bigint AS "startMs",
    (EXTRACT(EPOCH FROM b."endAt") * 1000)::bigint AS "endMs",
    b.status, b.source, b."createdById"::text AS "createdById", b."customerName", b."customerPhone",
    b."priceTotal", b."paidAtVenue",
    (EXTRACT(EPOCH FROM b."confirmDeadline") * 1000)::bigint AS "deadlineMs",
    (EXTRACT(EPOCH FROM b."confirmedAt") * 1000)::bigint AS "confirmedMs",
    (EXTRACT(EPOCH FROM b."cancelledAt") * 1000)::bigint AS "cancelledMs",
    (EXTRACT(EPOCH FROM b."createdAt") * 1000)::bigint AS "createdMs""#;

#[derive(Debug, Clone, FromRow)]
pub struct BookingRow {
    pub id: String,
    #[sqlx(rename = "courtId")]
    pub court_id: String,
    #[sqlx(rename = "seriesId")]
    pub series_id: Option<String>,
    #[sqlx(rename = "startMs")]
    pub start_ms: i64,
    #[sqlx(rename = "endMs")]
    pub end_ms: i64,
    pub status: BookingStatus,
    pub source: BookingSource,
    #[sqlx(rename = "createdById")]
    pub created_by_id: String,
    #[sqlx(rename = "customerName")]
    pub customer_name: Option<String>,
    #[sqlx(rename = "customerPhone")]
    pub customer_phone: Option<String>,
    #[sqlx(rename = "priceTotal")]
    pub price_total: i32,
    #[sqlx(rename = "paidAtVenue")]
    pub paid_at_venue: bool,
    #[sqlx(rename = "deadlineMs")]
    pub deadline_ms: Option<i64>,
    #[sqlx(rename = "confirmedMs")]
    pub confirmed_ms: Option<i64>,
    #[sqlx(rename = "cancelledMs")]
    pub cancelled_ms: Option<i64>,
    #[sqlx(rename = "createdMs")]
    pub created_ms: i64,
}

impl BookingRow {
    pub fn view(&self) -> Result<BookingView, AppError> {
        Ok(BookingView {
            id: db_uuid(&self.id)?,
            court_id: db_uuid(&self.court_id)?,
            series_id: self.series_id.as_deref().map(db_uuid).transpose()?,
            start_at: iso_from_ms(self.start_ms)?,
            end_at: iso_from_ms(self.end_ms)?,
            status: self.status,
            source: self.source,
            price_total: self.price_total,
            confirm_deadline: iso_from_ms_opt(self.deadline_ms)?,
            confirmed_at: iso_from_ms_opt(self.confirmed_ms)?,
            cancelled_at: iso_from_ms_opt(self.cancelled_ms)?,
            created_at: iso_from_ms(self.created_ms)?,
        })
    }

    pub fn owner_view(
        &self,
        creator: Option<(String, Option<String>)>,
    ) -> Result<OwnerBookingView, AppError> {
        let customer = match creator {
            Some((name, phone)) if self.source != BookingSource::Phone => {
                BookingCustomer { name, phone }
            }
            _ => BookingCustomer {
                name: self.customer_name.clone().unwrap_or_default(),
                phone: self.customer_phone.clone(),
            },
        };
        Ok(OwnerBookingView {
            booking: self.view()?,
            paid_at_venue: self.paid_at_venue,
            customer,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct DetailRow {
    #[sqlx(flatten)]
    pub booking: BookingRow,
    #[sqlx(rename = "courtName")]
    court_name: String,
    sport: Sport,
    #[sqlx(rename = "venueId")]
    venue_id: String,
    #[sqlx(rename = "ownerId")]
    owner_id: String,
    #[sqlx(rename = "venueName")]
    venue_name: String,
    #[sqlx(rename = "venuePhone")]
    venue_phone: String,
    #[sqlx(rename = "matchId")]
    match_id: Option<String>,
    #[sqlx(rename = "matchStatus")]
    match_status: Option<MatchStatus>,
    capacity: Option<i32>,
    #[sqlx(rename = "joinedCount")]
    joined_count: Option<i32>,
    #[sqlx(rename = "pricePerSlot")]
    price_per_slot: Option<i32>,
}

impl DetailRow {
    pub fn owned_by(&self, scope: VenueScope) -> Result<bool, AppError> {
        in_scope(scope, &self.venue_id, &self.owner_id)
    }

    fn match_summary(&self) -> Result<Option<MatchSummary>, AppError> {
        match (
            &self.match_id,
            self.match_status,
            self.capacity,
            self.joined_count,
            self.price_per_slot,
        ) {
            (Some(id), Some(status), Some(capacity), Some(joined_count), Some(price_per_slot)) => {
                Ok(Some(MatchSummary {
                    id: db_uuid(id)?,
                    status,
                    capacity,
                    joined_count,
                    price_per_slot,
                }))
            }
            _ => Ok(None),
        }
    }

    pub fn my_view(&self) -> Result<MyBookingView, AppError> {
        Ok(MyBookingView {
            booking: self.booking.view()?,
            court_name: self.court_name.clone(),
            venue_name: self.venue_name.clone(),
            venue_phone: self.venue_phone.clone(),
            sport: self.sport,
            r#match: self.match_summary()?,
        })
    }
}

pub fn in_scope(scope: VenueScope, venue_id: &str, owner_id: &str) -> Result<bool, AppError> {
    Ok(match scope {
        VenueScope::Owner(id) => db_uuid(owner_id)? == id,
        VenueScope::Venue(id) => db_uuid(venue_id)? == id,
    })
}

pub fn detail_sql(filter: &str) -> String {
    format!(
        r#"SELECT {BOOKING_COLUMNS}, c.name AS "courtName", c.sport, v.id::text AS "venueId",
               v."ownerId"::text AS "ownerId", v.name AS "venueName", v.phone AS "venuePhone",
               m.id::text AS "matchId", m.status AS "matchStatus", m.capacity, m."joinedCount", m."pricePerSlot"
           FROM "Booking" b
           JOIN "Court" c ON c.id = b."courtId"
           JOIN "Venue" v ON v.id = c."venueId"
           LEFT JOIN "Match" m ON m."bookingId" = b.id
           WHERE {filter}"#
    )
}

pub async fn fetch_detail(
    conn: &mut PgConnection,
    booking_id: &str,
) -> Result<Option<DetailRow>, AppError> {
    Ok(sqlx::query_as(&detail_sql("b.id = $1::text::uuid"))
        .bind(booking_id)
        .fetch_optional(conn)
        .await?)
}
