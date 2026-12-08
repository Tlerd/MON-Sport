use serde_json::{Map, Value};

use super::account::js_trim;
use super::account_input::{as_object, phone_field};
use super::availability::is_valid_nestjs_uuid;
use super::booking::Sport;
use super::convert::js_len;
use super::messages::{MSG_GRID, MSG_HOURS, MSG_INVALID, MSG_PRICE, MSG_PRICE_MAX, MSG_RANGE};

const SAFE_INT: f64 = 9_007_199_254_740_991.0;
const PRICE_MAX: i64 = 10_000_000;
const MINUTE_STEP: i64 = 30;

type Fail = &'static str;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VenuePatch {
    pub owner_id: Option<String>,
    pub name: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub opens_at: Option<i32>,
    pub closes_at: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VenueFields {
    pub owner_id: String,
    pub name: String,
    pub address: String,
    pub phone: String,
    pub opens_at: i32,
    pub closes_at: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourtFields {
    pub name: String,
    pub sport: Sport,
    pub price_normal: i32,
    pub price_peak: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CourtPatch {
    pub name: Option<String>,
    pub price_normal: Option<i32>,
    pub price_peak: Option<i32>,
}

fn js_int(value: &Value) -> Option<i64> {
    let number = value.as_f64()?;
    if number.fract() != 0.0 || number.abs() > SAFE_INT {
        return None;
    }
    Some(number as i64)
}

fn field<'a>(
    obj: &'a Map<String, Value>,
    key: &str,
    required: bool,
) -> Result<Option<&'a Value>, Fail> {
    match obj.get(key) {
        Some(value) => Ok(Some(value)),
        None if required => Err(MSG_INVALID),
        None => Ok(None),
    }
}

fn uuid_field(obj: &Map<String, Value>, key: &str, required: bool) -> Result<Option<String>, Fail> {
    let Some(value) = field(obj, key, required)? else {
        return Ok(None);
    };
    match value.as_str() {
        Some(text) if is_valid_nestjs_uuid(text) => Ok(Some(text.to_owned())),
        _ => Err(MSG_INVALID),
    }
}

fn text_field(
    obj: &Map<String, Value>,
    key: &str,
    max: usize,
    required: bool,
) -> Result<Option<String>, Fail> {
    let Some(value) = field(obj, key, required)? else {
        return Ok(None);
    };
    let Some(raw) = value.as_str() else {
        return Err(MSG_INVALID);
    };
    let text = js_trim(raw);
    if !(1..=max).contains(&js_len(text)) {
        return Err(MSG_INVALID);
    }
    Ok(Some(text.to_owned()))
}

fn phone_optional(obj: &Map<String, Value>, required: bool) -> Result<Option<String>, Fail> {
    if !required && !obj.contains_key("phone") {
        return Ok(None);
    }
    phone_field(obj).map(Some)
}

fn minutes_field(
    obj: &Map<String, Value>,
    key: &str,
    min: i64,
    max: i64,
    required: bool,
) -> Result<Option<i32>, Fail> {
    let Some(value) = field(obj, key, required)? else {
        return Ok(None);
    };
    let minutes = js_int(value).ok_or(MSG_INVALID)?;
    if !(min..=max).contains(&minutes) {
        return Err(MSG_RANGE);
    }
    if minutes % MINUTE_STEP != 0 {
        return Err(MSG_GRID);
    }
    i32::try_from(minutes).map(Some).map_err(|_| MSG_INVALID)
}

fn price_field(obj: &Map<String, Value>, key: &str, required: bool) -> Result<Option<i32>, Fail> {
    let Some(value) = field(obj, key, required)? else {
        return Ok(None);
    };
    let price = js_int(value).ok_or(MSG_INVALID)?;
    if price <= 0 {
        return Err(MSG_PRICE);
    }
    if price > PRICE_MAX {
        return Err(MSG_PRICE_MAX);
    }
    i32::try_from(price).map(Some).map_err(|_| MSG_INVALID)
}

fn sport_field(obj: &Map<String, Value>) -> Result<Sport, Fail> {
    match obj.get("sport").and_then(Value::as_str) {
        Some("FOOTBALL") => Ok(Sport::Football),
        Some("BADMINTON") => Ok(Sport::Badminton),
        _ => Err(MSG_INVALID),
    }
}

fn reject_unknown(obj: &Map<String, Value>, known: &[&str]) -> Result<(), Fail> {
    if obj.keys().any(|key| !known.contains(&key.as_str())) {
        return Err(MSG_INVALID);
    }
    Ok(())
}

fn venue_fields(obj: &Map<String, Value>, required: bool) -> Result<VenuePatch, Fail> {
    Ok(VenuePatch {
        owner_id: uuid_field(obj, "ownerId", required)?,
        name: text_field(obj, "name", 100, required)?,
        address: text_field(obj, "address", 200, required)?,
        phone: phone_optional(obj, required)?,
        opens_at: minutes_field(obj, "opensAt", 0, 1410, required)?,
        closes_at: minutes_field(obj, "closesAt", 30, 1440, required)?,
    })
}

pub fn validate_venue_input(value: &Value) -> Result<VenueFields, Fail> {
    let patch = venue_fields(as_object(value)?, true)?;
    let (Some(owner_id), Some(name), Some(address), Some(phone), Some(opens_at), Some(closes_at)) = (
        patch.owner_id,
        patch.name,
        patch.address,
        patch.phone,
        patch.opens_at,
        patch.closes_at,
    ) else {
        return Err(MSG_INVALID);
    };
    if closes_at <= opens_at {
        return Err(MSG_HOURS);
    }
    Ok(VenueFields {
        owner_id,
        name,
        address,
        phone,
        opens_at,
        closes_at,
    })
}

pub fn validate_venue_update(value: &Value) -> Result<VenuePatch, Fail> {
    venue_fields(as_object(value)?, false)
}

pub fn validate_owner_venue_update(value: &Value) -> Result<VenuePatch, Fail> {
    let obj = as_object(value)?;
    let opens_at = minutes_field(obj, "opensAt", 0, 1410, false)?;
    let closes_at = minutes_field(obj, "closesAt", 30, 1440, false)?;
    reject_unknown(obj, &["opensAt", "closesAt"])?;
    if opens_at.is_none() && closes_at.is_none() {
        return Err(MSG_INVALID);
    }
    Ok(VenuePatch {
        opens_at,
        closes_at,
        ..VenuePatch::default()
    })
}

pub fn validate_court_input(value: &Value) -> Result<CourtFields, Fail> {
    let obj = as_object(value)?;
    let name = text_field(obj, "name", 50, true)?;
    let sport = sport_field(obj)?;
    let price_normal = price_field(obj, "priceNormal", true)?;
    let price_peak = price_field(obj, "pricePeak", true)?;
    let (Some(name), Some(price_normal), Some(price_peak)) = (name, price_normal, price_peak)
    else {
        return Err(MSG_INVALID);
    };
    Ok(CourtFields {
        name,
        sport,
        price_normal,
        price_peak,
    })
}

pub fn validate_court_update(value: &Value) -> Result<CourtPatch, Fail> {
    let obj = as_object(value)?;
    let name = text_field(obj, "name", 50, false)?;
    let price_normal = price_field(obj, "priceNormal", false)?;
    let price_peak = price_field(obj, "pricePeak", false)?;
    reject_unknown(obj, &["name", "priceNormal", "pricePeak"])?;
    Ok(CourtPatch {
        name,
        price_normal,
        price_peak,
    })
}

pub fn validate_owner_court_update(value: &Value) -> Result<CourtPatch, Fail> {
    let obj = as_object(value)?;
    let price_normal = price_field(obj, "priceNormal", false)?;
    let price_peak = price_field(obj, "pricePeak", false)?;
    reject_unknown(obj, &["priceNormal", "pricePeak"])?;
    if price_normal.is_none() && price_peak.is_none() {
        return Err(MSG_INVALID);
    }
    Ok(CourtPatch {
        name: None,
        price_normal,
        price_peak,
    })
}
