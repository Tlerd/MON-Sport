use serde_json::{Map, Value};
use uuid::Uuid;

use super::account::SkillLevel;
use super::booking::Sport;
use super::booking_time::is_real_date;
use super::match_views::JoinMode;
use super::messages::{MSG_INVALID, MSG_MATCH_CAPACITY, MSG_MATCH_PRICE, MSG_RATE_CHOICE};

const CAPACITY_MIN: f64 = 2.0;
const CAPACITY_MAX: f64 = 30.0;
const PRICE_PER_SLOT_MAX: f64 = 10_000_000.0;

type Fail = &'static str;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LobbyQuery {
    pub sport: Option<Sport>,
    pub date: Option<String>,
    pub level: Option<SkillLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMatch {
    pub booking_id: Uuid,
    pub capacity: i32,
    pub price_per_slot: i32,
    pub join_mode: JoinMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rating {
    pub stars: Option<i32>,
    pub no_show: bool,
}

pub fn parse_lobby_query(pairs: &[(String, String)]) -> Option<LobbyQuery> {
    let mut query = LobbyQuery::default();
    for (key, value) in pairs {
        match key.as_str() {
            "sport" if query.sport.is_none() => {
                query.sport = Some(match value.as_str() {
                    "FOOTBALL" => Sport::Football,
                    "BADMINTON" => Sport::Badminton,
                    _ => return None,
                });
            }
            "date" if query.date.is_none() && is_real_date(value) => {
                query.date = Some(value.clone());
            }
            "level" if query.level.is_none() => {
                query.level = Some(match value.as_str() {
                    "BEGINNER" => SkillLevel::Beginner,
                    "INTERMEDIATE" => SkillLevel::Intermediate,
                    "ADVANCED" => SkillLevel::Advanced,
                    _ => return None,
                });
            }
            _ => return None,
        }
    }
    Some(query)
}

pub fn is_zod_uuid(text: &str) -> Option<Uuid> {
    let uuid = Uuid::parse_str(text).ok()?;
    let bytes = text.as_bytes();
    let rfc = bytes.len() == 36
        && matches!(bytes[14], b'1'..=b'8')
        && matches!(bytes[19], b'8' | b'9' | b'a' | b'b' | b'A' | b'B');
    let edge =
        bytes.len() == 36 && (uuid.is_nil() || text == "ffffffff-ffff-ffff-ffff-ffffffffffff");
    (rfc || edge).then_some(uuid)
}

fn integer(value: Option<&Value>, min: f64, max: f64) -> Option<i32> {
    value
        .and_then(Value::as_f64)
        .filter(|n| n.fract() == 0.0 && (min..=max).contains(n))
        .map(|n| n as i32)
}

fn only_keys(obj: &Map<String, Value>, known: &[&str]) -> bool {
    obj.keys().all(|key| known.contains(&key.as_str()))
}

pub fn validate_create_match(value: &Value) -> Result<NewMatch, Fail> {
    let obj = value.as_object().ok_or(MSG_INVALID)?;
    let booking_id = obj
        .get("bookingId")
        .and_then(Value::as_str)
        .and_then(is_zod_uuid)
        .ok_or(MSG_INVALID)?;
    let capacity =
        integer(obj.get("capacity"), CAPACITY_MIN, CAPACITY_MAX).ok_or(MSG_MATCH_CAPACITY)?;
    let price_per_slot =
        integer(obj.get("pricePerSlot"), 0.0, PRICE_PER_SLOT_MAX).ok_or(MSG_MATCH_PRICE)?;
    let join_mode = match obj.get("joinMode").map(Value::as_str) {
        None => JoinMode::Instant,
        Some(Some("INSTANT")) => JoinMode::Instant,
        Some(Some("APPROVAL")) => JoinMode::Approval,
        Some(_) => return Err(MSG_INVALID),
    };
    if !only_keys(obj, &["bookingId", "capacity", "pricePerSlot", "joinMode"]) {
        return Err(MSG_INVALID);
    }
    Ok(NewMatch {
        booking_id,
        capacity,
        price_per_slot,
        join_mode,
    })
}

pub fn validate_rating(value: &Value) -> Result<Rating, Fail> {
    let obj = value.as_object().ok_or(MSG_INVALID)?;
    let stars = match obj.get("stars") {
        Some(Value::Null) => None,
        other => Some(integer(other, 1.0, 5.0).ok_or(MSG_INVALID)?),
    };
    let no_show = obj
        .get("noShow")
        .and_then(Value::as_bool)
        .ok_or(MSG_INVALID)?;
    if !only_keys(obj, &["stars", "noShow"]) {
        return Err(MSG_INVALID);
    }
    if no_show != stars.is_none() {
        return Err(MSG_RATE_CHOICE);
    }
    Ok(Rating { stars, no_show })
}
