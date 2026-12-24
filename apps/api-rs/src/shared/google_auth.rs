use serde_json::{Map, Value};

use super::account::{is_valid_phone, js_trim};
use super::messages::{MSG_CONSENT, MSG_INVALID, MSG_NAME, MSG_PHONE};

#[derive(Debug, PartialEq, Eq)]
pub enum OtpRequest {
    Signup { phone: String },
    Verify,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CompleteRequest {
    pub name: String,
    pub phone: String,
    pub code: Option<String>,
}

type Fields = Map<String, Value>;

fn fields(value: &Value) -> Result<&Fields, &'static str> {
    value.as_object().ok_or(MSG_INVALID)
}

fn text<'a>(fields: &'a Fields, key: &str) -> Option<&'a str> {
    fields.get(key).and_then(Value::as_str)
}

fn name(fields: &Fields) -> Result<String, &'static str> {
    let name = js_trim(text(fields, "name").ok_or(MSG_NAME)?);
    if !(1..=100).contains(&name.encode_utf16().count()) {
        return Err(MSG_NAME);
    }
    Ok(name.to_owned())
}

fn phone(fields: &Fields) -> Result<String, &'static str> {
    let phone = text(fields, "phone").ok_or(MSG_INVALID)?;
    if !is_valid_phone(phone) {
        return Err(MSG_PHONE);
    }
    Ok(phone.to_owned())
}

fn code(fields: &Fields) -> Result<String, &'static str> {
    text(fields, "code")
        .filter(|code| code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit()))
        .map(str::to_owned)
        .ok_or(MSG_INVALID)
}

fn consent(fields: &Fields) -> Result<(), &'static str> {
    if fields.get("consent") != Some(&Value::Bool(true)) {
        return Err(MSG_CONSENT);
    }
    Ok(())
}

pub fn validate_otp_request(value: &Value) -> Result<OtpRequest, &'static str> {
    let fields = fields(value)?;
    match text(fields, "purpose") {
        Some("google_signup") => {
            let phone = phone(fields)?;
            consent(fields)?;
            Ok(OtpRequest::Signup { phone })
        }
        Some("google_verify") => Ok(OtpRequest::Verify),
        _ => Err(MSG_INVALID),
    }
}

pub fn validate_complete(
    value: &Value,
    otp_required: bool,
) -> Result<CompleteRequest, &'static str> {
    let fields = fields(value)?;
    let request = CompleteRequest {
        name: name(fields)?,
        phone: phone(fields)?,
        code: if otp_required {
            Some(code(fields)?)
        } else {
            None
        },
    };
    consent(fields)?;
    Ok(request)
}

pub fn validate_verify_code(value: &Value) -> Result<String, &'static str> {
    code(fields(value)?)
}

pub fn link_password(value: &Value) -> Option<&str> {
    text(value.as_object()?, "password").filter(|password| !password.is_empty())
}
