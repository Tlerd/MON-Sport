use time::OffsetDateTime;
use uuid::Uuid;

use super::match_specs::MATCHES;
use super::specs::{BASE_USERS, BASE_VENUES, DEMO_USERS, PLAIN_BOOKINGS};
use super::{
    DemoData, SeedBooking, SeedCourt, SeedError, SeedMatch, SeedMatchPlayer, SeedUser, SeedVenue,
};
use crate::shared::booking::{BookingStatus, Sport};
use crate::shared::booking_time::{
    DAY_MS, HOUR_MS, MINUTE_MS, VN_OFFSET_MS, booking_price, confirm_deadline, from_unix_ms,
    to_unix_ms,
};

struct BookingWindow {
    day: i64,
    hour: i64,
    hours: i64,
}

fn vn_midnight_ms(now: OffsetDateTime) -> i128 {
    ((to_unix_ms(now) + VN_OFFSET_MS).div_euclid(DAY_MS)) * DAY_MS - VN_OFFSET_MS
}

fn user_by_name<'a>(users: &'a [SeedUser], name: &str) -> Result<&'a SeedUser, SeedError> {
    users
        .iter()
        .find(|u| u.name == name)
        .ok_or_else(|| SeedError::Time(format!("Unknown seed user: {name}")))
}

fn make_booking(
    court: &(Uuid, Sport, i32, i32),
    today_ms: i128,
    requested_at: OffsetDateTime,
    window: BookingWindow,
    user_id: Uuid,
    status: BookingStatus,
) -> Result<SeedBooking, SeedError> {
    let start_ms = today_ms + i128::from(window.day) * DAY_MS + i128::from(window.hour) * HOUR_MS;
    let end_ms = start_ms + i128::from(window.hours) * HOUR_MS;
    let start_at = from_unix_ms(start_ms).ok_or_else(|| SeedError::Time("startAt".into()))?;
    let end_at = from_unix_ms(end_ms).ok_or_else(|| SeedError::Time("endAt".into()))?;
    let price_total = i32::try_from(booking_price(start_at, end_at, court.2, court.3))
        .map_err(|_| SeedError::Time("priceTotal".into()))?;
    let deadline = if status == BookingStatus::Pending {
        Some(
            confirm_deadline(requested_at, start_at)
                .ok_or_else(|| SeedError::Time("confirmDeadline".into()))?,
        )
    } else {
        None
    };
    let confirmed_at = (status == BookingStatus::Confirmed).then_some(requested_at);
    Ok(SeedBooking {
        id: Uuid::now_v7(),
        court_id: court.0,
        start_at,
        end_at,
        status,
        created_by_id: user_id,
        price_total,
        created_at: requested_at,
        confirm_deadline: deadline,
        confirmed_at,
    })
}

pub fn build_demo_data(now: OffsetDateTime) -> Result<DemoData, SeedError> {
    let users: Vec<SeedUser> = BASE_USERS
        .iter()
        .chain(DEMO_USERS.iter())
        .map(|spec| SeedUser {
            id: Uuid::now_v7(),
            name: spec.name,
            phone: spec.phone,
            role: spec.role,
            skill_level: spec.skill_level,
        })
        .collect();

    let venues: Vec<SeedVenue> = BASE_VENUES
        .iter()
        .map(|spec| SeedVenue {
            id: Uuid::now_v7(),
            name: spec.name,
            owner_phone: spec.owner_phone,
            sport: spec.sport,
            courts: ["Sân 1", "Sân 2"]
                .into_iter()
                .map(|name| SeedCourt {
                    id: Uuid::now_v7(),
                    name,
                    price_normal: spec.price_normal,
                    price_peak: spec.price_peak,
                })
                .collect(),
        })
        .collect();

    let courts: Vec<(Uuid, Sport, i32, i32)> = venues
        .iter()
        .flat_map(|v| {
            v.courts
                .iter()
                .map(move |c| (c.id, v.sport, c.price_normal, c.price_peak))
        })
        .collect();

    let today_ms = vn_midnight_ms(now);
    let requested_ms = to_unix_ms(now) - 5 * MINUTE_MS;
    let requested_at =
        from_unix_ms(requested_ms).ok_or_else(|| SeedError::Time("requestedAt".into()))?;

    let mut bookings = Vec::new();
    let mut matches = Vec::new();
    let mut match_players = Vec::new();

    for spec in MATCHES {
        let court = courts
            .get(spec.court)
            .ok_or_else(|| SeedError::Time("court index".into()))?;
        let host = user_by_name(&users, spec.host)?;
        let booking = make_booking(
            court,
            today_ms,
            requested_at,
            BookingWindow {
                day: spec.day,
                hour: spec.hour,
                hours: spec.hours,
            },
            host.id,
            BookingStatus::Confirmed,
        )?;
        let match_id = Uuid::now_v7();
        let step = 1000_i64 * i64::from(spec.capacity);
        let price_per_slot =
            i32::try_from(((i64::from(booking.price_total) + step - 1) / step) * 1000)
                .map_err(|_| SeedError::Time("pricePerSlot".into()))?;
        let active_count = i32::try_from(1 + spec.others.len())
            .map_err(|_| SeedError::Time("joinedCount".into()))?;
        matches.push(SeedMatch {
            id: match_id,
            booking_id: booking.id,
            host_id: host.id,
            sport: court.1,
            capacity: spec.capacity,
            price_per_slot,
            joined_count: active_count,
            join_mode: spec.mode,
            created_at: requested_at,
        });
        bookings.push(booking);

        for (index, name) in std::iter::once(&spec.host)
            .chain(spec.others.iter())
            .enumerate()
        {
            let player = user_by_name(&users, name)?;
            let offset = i128::try_from(index).unwrap_or(0) * MINUTE_MS;
            let joined_at = from_unix_ms(requested_ms + offset)
                .ok_or_else(|| SeedError::Time("joinedAt".into()))?;
            match_players.push(SeedMatchPlayer {
                match_id,
                user_id: player.id,
                status: "ACTIVE",
                joined_at,
            });
        }
        for name in spec.pending {
            let player = user_by_name(&users, name)?;
            match_players.push(SeedMatchPlayer {
                match_id,
                user_id: player.id,
                status: "PENDING",
                joined_at: now,
            });
        }
    }

    for spec in PLAIN_BOOKINGS {
        let court = courts
            .get(spec.court)
            .ok_or_else(|| SeedError::Time("court index".into()))?;
        let customer = user_by_name(&users, spec.customer)?;
        bookings.push(make_booking(
            court,
            today_ms,
            requested_at,
            BookingWindow {
                day: spec.day,
                hour: spec.hour,
                hours: spec.hours,
            },
            customer.id,
            spec.status,
        )?);
    }

    Ok(DemoData {
        users,
        venues,
        bookings,
        matches,
        match_players,
    })
}
