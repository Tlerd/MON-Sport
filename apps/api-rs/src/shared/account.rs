use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use super::booking::LoginRequest;
use super::common_passwords::is_weak_password;
use super::messages::{
    MSG_CONSENT, MSG_INVALID, MSG_LOGIN_INVALID, MSG_NAME, MSG_PASSWORD_LENGTH, MSG_PASSWORD_MAX,
    MSG_PHONE, MSG_WEAK_PASSWORD,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "SkillLevel", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SkillLevel {
    Beginner,
    Intermediate,
    Advanced,
}

impl SkillLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Beginner => "BEGINNER",
            Self::Intermediate => "INTERMEDIATE",
            Self::Advanced => "ADVANCED",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegisterRequest {
    pub name: String,
    pub phone: String,
    pub password: String,
    #[schema(required = false, value_type = SkillLevel)]
    pub skill_level: Option<SkillLevel>,
    pub consent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConsentInput {
    pub consent: bool,
}

pub fn js_trim(input: &str) -> &str {
    input.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

pub fn is_valid_phone(phone: &str) -> bool {
    let bytes = phone.as_bytes();
    bytes.len() == 10 && bytes[0] == b'0' && bytes[1..].iter().all(u8::is_ascii_digit)
}

pub fn validate_register(value: &Value) -> Result<RegisterRequest, &'static str> {
    let Some(obj) = value.as_object() else {
        return Err(MSG_INVALID);
    };
    let Some(raw_name) = obj.get("name").and_then(Value::as_str) else {
        return Err(MSG_NAME);
    };
    let name = js_trim(raw_name);
    let name_len = name.chars().count();
    if !(1..=100).contains(&name_len) {
        return Err(MSG_NAME);
    }
    let Some(phone) = obj.get("phone").and_then(Value::as_str) else {
        return Err(MSG_INVALID);
    };
    if !is_valid_phone(phone) {
        return Err(MSG_PHONE);
    }
    let Some(password) = obj.get("password").and_then(Value::as_str) else {
        return Err(MSG_INVALID);
    };
    let pw_len = password.chars().count();
    if pw_len < 8 {
        return Err(MSG_PASSWORD_LENGTH);
    }
    if pw_len > 128 {
        return Err(MSG_PASSWORD_MAX);
    }
    let skill_level = match obj.get("skillLevel") {
        None => None,
        Some(Value::String(s)) => match s.as_str() {
            "BEGINNER" => Some(SkillLevel::Beginner),
            "INTERMEDIATE" => Some(SkillLevel::Intermediate),
            "ADVANCED" => Some(SkillLevel::Advanced),
            _ => return Err(MSG_INVALID),
        },
        Some(_) => return Err(MSG_INVALID),
    };
    if obj.get("consent") != Some(&Value::Bool(true)) {
        return Err(MSG_CONSENT);
    }
    if is_weak_password(password, phone) {
        return Err(MSG_WEAK_PASSWORD);
    }
    Ok(RegisterRequest {
        name: name.to_owned(),
        phone: phone.to_owned(),
        password: password.to_owned(),
        skill_level,
        consent: true,
    })
}

pub fn validate_login(value: &Value) -> Result<LoginRequest, &'static str> {
    let Some(obj) = value.as_object() else {
        return Err(MSG_LOGIN_INVALID);
    };
    let Some(phone) = obj.get("phone").and_then(Value::as_str) else {
        return Err(MSG_LOGIN_INVALID);
    };
    if !is_valid_phone(phone) {
        return Err(MSG_LOGIN_INVALID);
    }
    let Some(password) = obj.get("password").and_then(Value::as_str) else {
        return Err(MSG_LOGIN_INVALID);
    };
    if password.is_empty() {
        return Err(MSG_LOGIN_INVALID);
    }
    Ok(LoginRequest {
        phone: phone.to_owned(),
        password: password.to_owned(),
    })
}

pub fn validate_consent(value: &Value) -> Result<ConsentInput, &'static str> {
    let Some(obj) = value.as_object() else {
        return Err(MSG_CONSENT);
    };
    if obj.get("consent") != Some(&Value::Bool(true)) {
        return Err(MSG_CONSENT);
    }
    Ok(ConsentInput { consent: true })
}
