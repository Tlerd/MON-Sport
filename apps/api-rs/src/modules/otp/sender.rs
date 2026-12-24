use std::time::Duration;

use reqwest::header::CONTENT_TYPE;
use reqwest::redirect::Policy;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::config::{EsmsCredentials, OtpProvider};

const TIMEOUT: Duration = Duration::from_secs(10);

pub(super) async fn deliver(
    pool: &PgPool,
    provider: &OtpProvider,
    phone: &str,
    code: &str,
) -> bool {
    match provider {
        OtpProvider::Esms(credentials) => send_esms(credentials, phone, code).await.is_some(),
        OtpProvider::Dev => write_outbox(pool, phone, code).await.is_ok(),
        OtpProvider::Unset | OtpProvider::Unknown => false,
    }
}

async fn write_outbox(pool: &PgPool, phone: &str, code: &str) -> Result<(), sqlx::Error> {
    sqlx::query(r#"INSERT INTO "DevOtpOutbox" (id, phone, code) VALUES ($1::text::uuid, $2, $3)"#)
        .bind(Uuid::now_v7().to_string())
        .bind(phone)
        .bind(code)
        .execute(pool)
        .await?;
    Ok(())
}

async fn send_esms(credentials: &EsmsCredentials, phone: &str, code: &str) -> Option<()> {
    let client = reqwest::Client::builder()
        .redirect(Policy::none())
        .no_proxy()
        .timeout(TIMEOUT)
        .build()
        .ok()?;
    let payload = json!({
        "ApiKey": credentials.api_key,
        "SecretKey": credentials.secret_key,
        "Brandname": credentials.brandname,
        "Phone": phone,
        "Content": format!("Ma OTP MONSPORT cua ban la {code}"),
        "SmsType": "2",
    });
    let response = client
        .post(credentials.endpoint())
        .header(CONTENT_TYPE, "application/json")
        .body(serde_json::to_vec(&payload).ok()?)
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let reply: Value = serde_json::from_slice(&response.bytes().await.ok()?).ok()?;
    (reply.get("CodeResult").and_then(Value::as_str) == Some("100")).then_some(())
}
