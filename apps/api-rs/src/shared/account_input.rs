use serde_json::{Map, Value};

use super::account::{is_valid_phone, js_trim};
use super::common_passwords::is_weak_password;
use super::convert::js_len;
use super::messages::{
    MSG_CONSENT, MSG_INVALID, MSG_NAME, MSG_PASSWORD_LENGTH, MSG_PASSWORD_MAX, MSG_PHONE,
    MSG_WEAK_PASSWORD,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAccount {
    pub name: String,
    pub phone: String,
    pub password: String,
}

pub fn as_object(value: &Value) -> Result<&Map<String, Value>, &'static str> {
    value.as_object().ok_or(MSG_INVALID)
}

fn name_field(obj: &Map<String, Value>) -> Result<String, &'static str> {
    let Some(raw) = obj.get("name").and_then(Value::as_str) else {
        return Err(MSG_NAME);
    };
    let name = js_trim(raw);
    if !(1..=100).contains(&js_len(name)) {
        return Err(MSG_NAME);
    }
    Ok(name.to_owned())
}

pub fn phone_field(obj: &Map<String, Value>) -> Result<String, &'static str> {
    let Some(phone) = obj.get("phone").and_then(Value::as_str) else {
        return Err(MSG_INVALID);
    };
    if !is_valid_phone(phone) {
        return Err(MSG_PHONE);
    }
    Ok(phone.to_owned())
}

fn password_field(obj: &Map<String, Value>) -> Result<String, &'static str> {
    let Some(password) = obj.get("password").and_then(Value::as_str) else {
        return Err(MSG_INVALID);
    };
    let length = js_len(password);
    if length < 8 {
        return Err(MSG_PASSWORD_LENGTH);
    }
    if length > 128 {
        return Err(MSG_PASSWORD_MAX);
    }
    Ok(password.to_owned())
}

fn credentials(obj: &Map<String, Value>) -> Result<NewAccount, &'static str> {
    let name = name_field(obj)?;
    let phone = phone_field(obj)?;
    let password = password_field(obj)?;
    Ok(NewAccount {
        name,
        phone,
        password,
    })
}

fn not_weak(account: NewAccount) -> Result<NewAccount, &'static str> {
    if is_weak_password(&account.password, &account.phone) {
        return Err(MSG_WEAK_PASSWORD);
    }
    Ok(account)
}

pub fn validate_create_owner(value: &Value) -> Result<NewAccount, &'static str> {
    let obj = as_object(value)?;
    not_weak(credentials(obj)?)
}

pub fn validate_create_staff(value: &Value) -> Result<NewAccount, &'static str> {
    let obj = as_object(value)?;
    let account = credentials(obj)?;
    if obj.get("consent") != Some(&Value::Bool(true)) {
        return Err(MSG_CONSENT);
    }
    let known = ["name", "phone", "password", "consent"];
    if obj.keys().any(|key| !known.contains(&key.as_str())) {
        return Err(MSG_INVALID);
    }
    not_weak(account)
}

pub fn validate_user_search(value: &Value) -> Result<String, &'static str> {
    phone_field(as_object(value)?)
}
