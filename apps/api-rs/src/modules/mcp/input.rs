use serde_json::{Map, Value};
use uuid::Uuid;

use crate::shared::account::js_trim;
use crate::shared::booking_input::{SlotRequest, is_iso_datetime, parse_instant};
use crate::shared::booking_time::is_real_date;
use crate::shared::match_input::{
    LobbyQuery, NewMatch, is_zod_uuid, parse_lobby_query, validate_create_match,
};
use crate::shared::messages::{MSG_MATCH_CAPACITY, MSG_MATCH_PRICE};

const NAME_MAX: usize = 100;
const OUT_OF_RANGE: &str = "Ngày ngoài khoảng 2000 đến 2999";
const SPORTS: [&str; 2] = ["FOOTBALL", "BADMINTON"];
const LEVELS: [&str; 3] = ["BEGINNER", "INTERMEDIATE", "ADVANCED"];
const JOIN_MODES: [&str; 2] = ["INSTANT", "APPROVAL"];

pub enum Call {
    Search {
        sport: Option<String>,
        name: Option<String>,
    },
    Availability {
        court_id: Uuid,
        date: String,
    },
    Request(SlotRequest),
    MyBookings,
    Cancel(Uuid),
    Matches(LobbyQuery),
    Open(NewMatch),
    Join(Uuid),
    Leave(Uuid),
}

pub fn type_name(value: Option<&Value>) -> &'static str {
    match value {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    }
}

struct Check<'a> {
    args: &'a Map<String, Value>,
    issues: Vec<String>,
}

impl<'a> Check<'a> {
    fn add(&mut self, key: &str, message: &str) {
        self.issues.push(format!("{key}: {message}"));
    }

    fn string(&mut self, key: &str) -> Option<&'a str> {
        let value = self.args.get(key);
        let text = value.and_then(Value::as_str);
        if text.is_none() {
            let got = type_name(value);
            self.add(
                key,
                &format!("Invalid input: expected string, received {got}"),
            );
        }
        text
    }

    fn uuid(&mut self, key: &str) -> Option<Uuid> {
        let text = self.string(key)?;
        let id = is_zod_uuid(text);
        if id.is_none() {
            self.add(key, "Invalid UUID");
        }
        id
    }

    fn date(&mut self, key: &str) -> Option<String> {
        let text = self.string(key)?;
        if !is_real_date(text) {
            self.add(key, "Invalid ISO date");
            return None;
        }
        Some(text.to_owned())
    }

    fn instant(&mut self, key: &str) -> Option<time::OffsetDateTime> {
        let text = self.string(key)?;
        let parsed = parse_instant(text);
        let year: Option<u32> = text.get(..4).and_then(|y| y.parse().ok());
        let formatted = is_iso_datetime(text);
        if !formatted {
            self.add(key, "Invalid ISO datetime");
        }
        let in_range = match parsed {
            Some(at) => (2000..=2999).contains(&at.to_offset(time::UtcOffset::UTC).year()),
            None => !formatted && year.is_some_and(|y| (2000..=2999).contains(&y)),
        };
        if !in_range {
            self.add(key, OUT_OF_RANGE);
        }
        parsed.filter(|_| in_range)
    }

    fn option(&mut self, key: &str, allowed: &[&str]) -> Option<String> {
        let value = self.args.get(key)?;
        let found = value.as_str().filter(|text| allowed.contains(text));
        if found.is_none() {
            let list: Vec<String> = allowed.iter().map(|a| format!("\"{a}\"")).collect();
            let list = list.join("|");
            self.add(key, &format!("Invalid option: expected one of {list}"));
        }
        found.map(str::to_owned)
    }

    fn integer(&mut self, key: &str, min: f64, max: f64, message: &str) {
        let valid = self
            .args
            .get(key)
            .and_then(Value::as_f64)
            .is_some_and(|n| n.fract() == 0.0 && (min..=max).contains(&n));
        if !valid {
            self.add(key, message);
        }
    }

    fn name(&mut self) -> Option<String> {
        if !self.args.contains_key("name") {
            return None;
        }
        let text = js_trim(self.string("name")?);
        let length = text.encode_utf16().count();
        if length == 0 {
            self.add("name", "Too small: expected string to have >=1 characters");
        }
        if length > NAME_MAX {
            self.add("name", "Too big: expected string to have <=100 characters");
        }
        Some(text.to_owned())
    }

    fn strict(&mut self, known: &[&str]) {
        let extra: Vec<String> = self
            .args
            .keys()
            .filter(|key| !known.contains(&key.as_str()))
            .map(|key| format!("\"{key}\""))
            .collect();
        let plural = if extra.len() > 1 { "s" } else { "" };
        if !extra.is_empty() {
            let list = extra.join(", ");
            self.issues
                .push(format!("Unrecognized key{plural}: {list}"));
        }
    }

    fn done(&mut self, known: &[&str], call: Option<Call>) -> Result<Call, String> {
        self.strict(known);
        match call {
            Some(call) if self.issues.is_empty() => Ok(call),
            _ => Err(self.issues.join(", ")),
        }
    }
}

pub fn parse(tool: &str, args: &Map<String, Value>) -> Option<Result<Call, String>> {
    let mut check = Check {
        args,
        issues: Vec::new(),
    };
    Some(match tool {
        "search_venues" => {
            let sport = check.option("sport", &SPORTS);
            let name = check.name();
            check.done(&["sport", "name"], Some(Call::Search { sport, name }))
        }
        "get_availability" => {
            let date = check.date("date");
            let court = check.uuid("courtId");
            let call = court
                .zip(date)
                .map(|(court_id, date)| Call::Availability { court_id, date });
            check.done(&["date", "courtId"], call)
        }
        "request_booking" => {
            let court = check.uuid("courtId");
            let start = check.instant("startAt");
            let end = check.instant("endAt");
            let call = court
                .zip(start)
                .zip(end)
                .map(|((court_id, start_at), end_at)| {
                    Call::Request(SlotRequest {
                        court_id,
                        start_at,
                        end_at,
                    })
                });
            check.done(&["courtId", "startAt", "endAt"], call)
        }
        "list_my_bookings" => check.done(&[], Some(Call::MyBookings)),
        "cancel_booking" => {
            let call = check.uuid("bookingId").map(Call::Cancel);
            check.done(&["bookingId"], call)
        }
        "list_matches" => {
            check.option("sport", &SPORTS);
            if args.contains_key("date") {
                check.date("date");
            }
            check.option("level", &LEVELS);
            let pairs: Vec<(String, String)> = args
                .iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect();
            let call = parse_lobby_query(&pairs).map(Call::Matches);
            check.done(&["sport", "date", "level"], call)
        }
        "open_match" => {
            check.uuid("bookingId");
            check.integer("capacity", 2.0, 30.0, MSG_MATCH_CAPACITY);
            check.integer("pricePerSlot", 0.0, 10_000_000.0, MSG_MATCH_PRICE);
            check.option("joinMode", &JOIN_MODES);
            let call = validate_create_match(&Value::Object(args.clone()))
                .ok()
                .map(Call::Open);
            check.done(&["bookingId", "capacity", "pricePerSlot", "joinMode"], call)
        }
        "join_match" | "leave_match" => {
            let call = check.uuid("matchId").map(|id| {
                if tool == "join_match" {
                    Call::Join(id)
                } else {
                    Call::Leave(id)
                }
            });
            check.done(&["matchId"], call)
        }
        _ => return None,
    })
}
