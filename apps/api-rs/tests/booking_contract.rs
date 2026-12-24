use std::error::Error;

use monsport_api::shared::booking_input::{
    validate_create_booking, validate_paid_at_venue, validate_phone_booking,
    validate_recurring_booking,
};
use monsport_api::shared::messages::MSG_PHONE;
use serde::Deserialize;
use serde_json::Value;

const VECTORS: &str = include_str!("../../../harness/contract-parity/booking-vectors.json");

#[derive(Deserialize)]
struct Case {
    kind: String,
    name: String,
    ok: bool,
    #[serde(default)]
    phone: bool,
    input: Value,
}

#[test]
fn ac_6_booking_request_vectors_match_rust() -> Result<(), Box<dyn Error>> {
    let cases: Vec<Case> = serde_json::from_str(VECTORS)?;
    for case in cases {
        let error = match case.kind.as_str() {
            "create" => validate_create_booking(&case.input).err(),
            "phone" => validate_phone_booking(&case.input).err(),
            "recurring" => validate_recurring_booking(&case.input).err(),
            _ => validate_paid_at_venue(&case.input).err(),
        };
        assert_eq!(error.is_none(), case.ok, "{}", case.name);
        if let Some(message) = error {
            assert_eq!(message == MSG_PHONE, case.phone, "{}", case.name);
        }
    }
    Ok(())
}
