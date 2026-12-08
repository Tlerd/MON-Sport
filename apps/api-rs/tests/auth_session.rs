use std::collections::HashMap;
use std::error::Error;
use std::net::SocketAddr;

use axum::body::Body;
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::{HeaderMap, HeaderValue, Request, header};
use monsport_api::app::AuthState;
use monsport_api::config::{Config, ConfigError, DEV_SESSION_SECRET, assert_session_secret};
use monsport_api::modules::auth::session::{
    SESSION_MS, clear_session_cookie, cookie_value, cookie_value_from_headers,
    format_session_cookie, issue_session, read_session,
};
use monsport_api::modules::auth::throttle::ip_bucket;
use monsport_api::modules::auth::{ClientIp, Passwords};
use monsport_api::shared::booking_time::to_unix_ms;
use serde::Deserialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const VECTORS_JSON: &str = include_str!("../../../harness/contract-parity/vectors.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionVectorRoot {
    session_cookie: SessionCookieVector,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionCookieVector {
    user_id: String,
    now: String,
    expected: String,
}

const NOW_ISO: &str = "2026-11-20T10:00:00+07:00";
const USER_ID: &str = "0199a1b2-0000-7000-8000-000000000001";

fn parse_ms(iso: &str) -> Result<i64, Box<dyn Error>> {
    let dt = OffsetDateTime::parse(iso, &Rfc3339)?;
    Ok(i64::try_from(to_unix_ms(dt))?)
}

#[test]
fn session_cookie_roundtrip_tamper_expiry_and_golden_vector() -> Result<(), Box<dyn Error>> {
    let now_ms = parse_ms(NOW_ISO)?;
    let issued =
        issue_session(DEV_SESSION_SECRET, USER_ID, now_ms).ok_or("issue_session returned None")?;
    let claims = read_session(DEV_SESSION_SECRET, Some(&issued), now_ms)
        .ok_or("read_session rejected issued cookie")?;
    assert_eq!(claims.user_id, USER_ID);
    assert_eq!(claims.issued_at_ms, now_ms);

    let parts: Vec<&str> = issued.split('.').collect();
    assert_eq!(parts.len(), 3);
    let forged = format!("{}.{}.forged", parts[0], parts[1]);
    assert!(read_session(DEV_SESSION_SECRET, Some(&forged), now_ms).is_none());

    assert!(read_session(DEV_SESSION_SECRET, Some(&issued), now_ms + SESSION_MS).is_none());
    assert!(read_session(DEV_SESSION_SECRET, Some(&issued), now_ms + SESSION_MS - 1).is_some());
    assert!(read_session(DEV_SESSION_SECRET, Some(&issued), now_ms + SESSION_MS + 1).is_none());

    let vectors: SessionVectorRoot = serde_json::from_str(VECTORS_JSON)?;
    let vec_now_ms = parse_ms(&vectors.session_cookie.now)?;
    let rust_cookie = issue_session(
        DEV_SESSION_SECRET,
        &vectors.session_cookie.user_id,
        vec_now_ms,
    )
    .ok_or("issue_session vector failed")?;
    assert_eq!(rust_cookie, vectors.session_cookie.expected);
    assert!(
        read_session(
            DEV_SESSION_SECRET,
            Some(&vectors.session_cookie.expected),
            vec_now_ms
        )
        .is_some()
    );
    Ok(())
}

#[test]
fn cookie_reading_and_formatting_match_express() -> Result<(), Box<dyn Error>> {
    assert_eq!(cookie_value(Some("session=%E0%A4%A"), "session"), None);
    assert_eq!(cookie_value(Some("session=%ZZ"), "session"), None);
    assert_eq!(
        cookie_value(Some("session=%E0%A4%A; session=ok"), "session"),
        None
    );
    assert_eq!(
        cookie_value(
            Some("other=1; session=abc%2Edef; session=second"),
            "session"
        )
        .as_deref(),
        Some("abc.def")
    );

    let mut headers = HeaderMap::new();
    headers.append(header::COOKIE, HeaderValue::from_static("a=1"));
    headers.append(
        header::COOKIE,
        HeaderValue::from_static("session=hello%20world"),
    );
    assert_eq!(
        cookie_value_from_headers(&headers, "session").as_deref(),
        Some("hello world")
    );

    let mut non_ascii_headers = HeaderMap::new();
    non_ascii_headers.append(
        header::COOKIE,
        HeaderValue::from_bytes(b"other=caf\xe9; session=hello%20world")?,
    );
    assert_eq!(
        cookie_value_from_headers(&non_ascii_headers, "session").as_deref(),
        Some("hello world")
    );

    let mut invalid_target = HeaderMap::new();
    invalid_target.append(
        header::COOKIE,
        HeaderValue::from_bytes(b"session=caf\xe9; session=ok")?,
    );
    assert_eq!(cookie_value_from_headers(&invalid_target, "session"), None);

    let now_ms = parse_ms(NOW_ISO)?;
    let dev = format_session_cookie("tok.1.mac", now_ms, false);
    assert_eq!(
        dev,
        "session=tok.1.mac; Max-Age=2592000; Path=/; Expires=Sun, 20 Dec 2026 03:00:00 GMT; HttpOnly; SameSite=Lax"
    );
    let prod = format_session_cookie("tok.1.mac", now_ms, true);
    assert_eq!(
        prod,
        "session=tok.1.mac; Max-Age=2592000; Path=/; Expires=Sun, 20 Dec 2026 03:00:00 GMT; HttpOnly; Secure; SameSite=Lax"
    );
    assert_eq!(
        clear_session_cookie(),
        "session=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT"
    );
    Ok(())
}

#[test]
fn assert_session_secret_matches_nestjs_rules() {
    for bad in [None, Some("short"), Some(DEV_SESSION_SECRET)] {
        assert_eq!(
            assert_session_secret(true, bad),
            Err(ConfigError::InvalidSessionSecret)
        );
    }
    let long = "x".repeat(32);
    assert_eq!(assert_session_secret(true, Some(&long)), Ok(()));
    assert_eq!(assert_session_secret(false, None), Ok(()));

    let map = HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://monsport:monsport@localhost:55432/monsport_test",
        ),
        ("NODE_ENV", "production"),
        ("SESSION_SECRET", "short"),
    ]);
    assert_eq!(
        Config::from_lookup(|k| map.get(k).map(|v| (*v).to_owned())).err(),
        Some(ConfigError::InvalidSessionSecret)
    );
}

#[test]
fn k_service_without_session_secret_is_error() -> Result<(), Box<dyn Error>> {
    let missing_secret = HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://monsport:monsport@localhost:55432/monsport_test",
        ),
        ("K_SERVICE", "monsport-api"),
    ]);
    assert_eq!(
        Config::from_lookup(|k| missing_secret.get(k).map(|v| (*v).to_owned())).err(),
        Some(ConfigError::InvalidSessionSecret)
    );

    let empty_k_service = HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://monsport:monsport@localhost:55432/monsport_test",
        ),
        ("K_SERVICE", ""),
    ]);
    let dev_cfg = Config::from_lookup(|k| empty_k_service.get(k).map(|v| (*v).to_owned()))?;
    assert!(!dev_cfg.is_production);

    let prod_secret = "x".repeat(32);
    let with_secret = HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://monsport:monsport@localhost:55432/monsport_test",
        ),
        ("K_SERVICE", "monsport-api"),
        ("SESSION_SECRET", prod_secret.as_str()),
    ]);
    let prod_cfg = Config::from_lookup(|k| with_secret.get(k).map(|v| (*v).to_owned()))?;
    assert!(prod_cfg.is_production);
    Ok(())
}

#[test]
fn debug_redacts_secrets_in_config_and_auth_state() -> Result<(), Box<dyn Error>> {
    let secret = "super-secret-value-at-least-32-chars";
    let db_url = "postgresql://secret-user:secret-pass@localhost:55432/db";
    let map = HashMap::from([("DATABASE_URL", db_url), ("SESSION_SECRET", secret)]);
    let config = Config::from_lookup(|k| map.get(k).map(|v| (*v).to_owned()))?;
    let auth = AuthState::from_config(&config);

    let cfg_dbg = format!("{config:?}");
    assert!(!cfg_dbg.contains("secret-pass"));
    assert!(!cfg_dbg.contains(secret));
    assert!(cfg_dbg.contains("[REDACTED]"));

    let auth_dbg = format!("{auth:?}");
    assert!(!auth_dbg.contains(secret));
    assert!(auth_dbg.contains("[REDACTED]"));
    Ok(())
}

#[tokio::test]
async fn client_ip_parses_xff_bytes_without_invalid_fallback() -> Result<(), Box<dyn Error>> {
    let mut two_headers = Request::get("/")
        .header("x-forwarded-for", "198.51.100.1")
        .header(
            "x-forwarded-for",
            HeaderValue::from_bytes(b"\xff, 203.0.113.7")?,
        )
        .body(Body::empty())?
        .into_parts()
        .0;
    two_headers
        .extensions
        .insert(ConnectInfo(SocketAddr::from(([10, 0, 0, 1], 1234))));
    let ClientIp(ip) = ClientIp::from_request_parts(&mut two_headers, &()).await?;
    assert_eq!(ip.as_deref(), Some("203.0.113.7"));

    let mut invalid_last = Request::get("/")
        .header(
            "x-forwarded-for",
            HeaderValue::from_bytes(b"203.0.113.7, \xff")?,
        )
        .body(Body::empty())?
        .into_parts()
        .0;
    invalid_last
        .extensions
        .insert(ConnectInfo(SocketAddr::from(([10, 0, 0, 1], 1234))));
    let ClientIp(ip) = ClientIp::from_request_parts(&mut invalid_last, &()).await?;
    assert_eq!(ip.as_deref(), Some("invalid"));

    let mut trailing_empty = Request::get("/")
        .header(
            "x-forwarded-for",
            HeaderValue::from_bytes(b"\xff, 203.0.113.7,   ")?,
        )
        .body(Body::empty())?
        .into_parts()
        .0;
    let ClientIp(ip) = ClientIp::from_request_parts(&mut trailing_empty, &()).await?;
    assert_eq!(ip.as_deref(), Some("203.0.113.7"));

    let mut empty_xff = Request::get("/")
        .header("x-forwarded-for", " , ")
        .body(Body::empty())?
        .into_parts()
        .0;
    empty_xff
        .extensions
        .insert(ConnectInfo(SocketAddr::from(([10, 0, 0, 1], 1234))));
    let ClientIp(ip) = ClientIp::from_request_parts(&mut empty_xff, &()).await?;
    assert_eq!(ip.as_deref(), Some("10.0.0.1"));
    Ok(())
}

#[test]
fn ip_bucket_matches_throttle_test_vectors() {
    assert_eq!(ip_bucket(Some("203.0.113.7")), "203.0.113.7");
    assert_eq!(ip_bucket(Some("::ffff:203.0.113.7")), "203.0.113.7");
    assert_eq!(ip_bucket(Some("2001:db8:1:2::a")), "2001:db8:1:2::/64");
    assert_eq!(
        ip_bucket(Some("2001:0db8:0001:0002:ffff:0:0:1")),
        "2001:db8:1:2::/64"
    );
    assert_eq!(ip_bucket(Some("2001:db8::1")), "2001:db8:0:0::/64");
    assert_eq!(ip_bucket(Some("fe80::1%eth0")), "fe80:0:0:0::/64");
    assert_eq!(ip_bucket(Some("::1")), "0:0:0:0::/64");
    assert_eq!(ip_bucket(None), "unknown");
}

#[tokio::test]
async fn passwords_hash_verify_and_semaphore_concurrency() -> Result<(), Box<dyn Error>> {
    let passwords = Passwords::new();
    let hashed = passwords
        .hash("san-cau-long-2026")
        .await
        .map_err(|e| format!("hash error: {:?}", e))?;
    assert!(hashed.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));

    assert!(
        passwords
            .verify(&hashed, "san-cau-long-2026")
            .await
            .map_err(|e| format!("verify error: {:?}", e))?
    );
    assert!(
        !passwords
            .verify(&hashed, "wrong-password")
            .await
            .map_err(|e| format!("verify error: {:?}", e))?
    );
    assert!(
        !passwords
            .verify("not-a-phc-string", "san-cau-long-2026")
            .await
            .map_err(|e| format!("verify error: {:?}", e))?
    );

    let tasks: Vec<_> = (0..6)
        .map(|_| {
            let pw = passwords.clone();
            let h = hashed.clone();
            tokio::spawn(async move { pw.verify(&h, "san-cau-long-2026").await })
        })
        .collect();
    for t in tasks {
        let ok = t
            .await?
            .map_err(|e| format!("concurrent verify error: {:?}", e))?;
        assert!(ok);
    }
    Ok(())
}
