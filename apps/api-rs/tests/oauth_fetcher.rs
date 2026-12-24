mod common;
mod oauth_world;

use std::time::{Duration, Instant};

use common::TestResult;
use monsport_api::modules::oauth::fetcher::{ClientMetadataFetcher, parse_metadata};
use monsport_api::modules::oauth::helpers::{cimd_hosts, public_origin, redirect_url};
use oauth_world::{CLIENT, Stub, StubReply, cimd};
use serde_json::{Value, json};

fn fetcher(hosts: Option<&str>) -> ClientMetadataFetcher {
    ClientMetadataFetcher::new(cimd_hosts(hosts))
}

#[test]
fn ac_5_only_https_client_ids_on_an_allowed_host_pass() {
    let allowed = fetcher(None);
    for ok in [
        CLIENT,
        "https://CLAUDE.ai/x",
        "https://claude.ai:443/x",
        "https://@claude.ai/x",
        "HTTPS://claude.ai/x",
    ] {
        assert!(allowed.is_allowed(ok), "{ok}");
    }
    for bad in [
        "http://claude.ai/x",
        "https://claude.ai:8443/x",
        "https://claude.ai:80/x",
        "https://claude.ai:8080/x",
        "https://claude.ai.evil.test/x",
        "https://evil.test/https://claude.ai/",
        "https://evil.test/?claude.ai",
        "https://evil.test\\@claude.ai@evil.test/",
        "https://claude.ai@evil.test/x",
        "https://u:p@claude.ai/x",
        "https://:p@claude.ai/x",
        "https://sub.claude.ai/x",
        "https://claude.ai./x",
        "https://127.0.0.1/x",
        "file:///etc/passwd",
        "claude.ai/x",
        "",
    ] {
        assert!(!allowed.is_allowed(bad), "{bad}");
    }
    assert!(!fetcher(Some("")).is_allowed(CLIENT));
    assert!(fetcher(Some(" A.test , claude.ai,")).is_allowed("https://a.test/x"));
}

#[test]
fn ac_5_a_metadata_document_is_checked_field_by_field() {
    let parse = |value: &Value| parse_metadata(CLIENT, value.to_string().as_bytes());
    let good = parse(&cimd()).map(|m| (m.client_name, m.redirect_uris.len()));
    assert_eq!(good, Some(("Claude".to_owned(), 1)));
    let without = |name: &str| {
        let mut doc = cimd();
        if let Some(object) = doc.as_object_mut() {
            object.remove(name);
        }
        doc
    };
    let with = |name: &str, value: Value| {
        let mut doc = cimd();
        doc[name] = value;
        doc
    };
    assert_eq!(
        parse(&without("client_name"))
            .map(|m| m.client_name)
            .as_deref(),
        Some("claude.ai")
    );
    assert!(parse(&without("token_endpoint_auth_method")).is_some());
    assert!(parse(&with("client_name", json!("x".repeat(100)))).is_some());
    for bad in [
        without("client_id"),
        without("redirect_uris"),
        with("client_id", json!("https://claude.ai/other")),
        with("redirect_uris", json!("https://claude.ai/cb")),
        with("redirect_uris", json!(["https://claude.ai/cb", 1])),
        with("token_endpoint_auth_method", json!("client_secret_post")),
        with("token_endpoint_auth_method", Value::Null),
        with("client_name", Value::Null),
        with("client_name", json!("")),
        with("client_name", json!(7)),
        with("client_name", json!("x".repeat(101))),
        with("client_name", json!("a\nb")),
        with("client_name", json!("a\u{7f}b")),
        json!([cimd()]),
        json!("text"),
        Value::Null,
    ] {
        assert!(parse(&bad).is_none(), "{bad}");
    }
    assert!(parse_metadata(CLIENT, b"").is_none());
    assert!(parse_metadata(CLIENT, format!("\u{feff}{}", cimd()).as_bytes()).is_none());
}

#[tokio::test]
async fn ac_5_the_fetch_refuses_redirects_errors_and_big_or_slow_documents() -> TestResult {
    let stub = Stub::start().await?;
    let fetcher = fetcher(None);
    fetcher.set_test_origin(Some(stub.origin.clone()));
    assert!(fetcher.fetch(CLIENT).await.is_some());

    let sized = |total: usize| {
        let mut body = cimd().to_string().into_bytes();
        body.resize(total, b' ');
        StubReply::Bytes(body)
    };
    stub.set(sized(10_240));
    assert!(fetcher.fetch(CLIENT).await.is_some());
    for reply in [
        sized(10_241),
        StubReply::Redirect,
        StubReply::Status(204),
        StubReply::Status(404),
    ] {
        stub.set(reply);
        assert!(fetcher.fetch(CLIENT).await.is_none());
    }
    stub.set(StubReply::Hang);
    let started = Instant::now();
    assert!(fetcher.fetch(CLIENT).await.is_none());
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_secs(4) && waited < Duration::from_secs(8),
        "{waited:?}"
    );

    let hits = stub.hits().len();
    assert!(fetcher.fetch("https://evil.test/x").await.is_none());
    assert_eq!(stub.hits().len(), hits);
    Ok(())
}

#[test]
fn ac_7_the_redirect_url_sets_parameters_like_url_search_params() {
    let url = |base: &str| {
        redirect_url(
            base,
            &[
                ("code", Some("c d")),
                ("state", None),
                ("iss", Some("https://m.test")),
            ],
        )
    };
    assert_eq!(
        url("https://a.test/cb?code=1&x=%7E&code=2").as_deref(),
        Some("https://a.test/cb?code=c+d&x=%7E&iss=https%3A%2F%2Fm.test")
    );
    assert_eq!(
        url("https://a.test").as_deref(),
        Some("https://a.test/?code=c+d&iss=https%3A%2F%2Fm.test")
    );
    assert_eq!(url("nonsense"), None);
    assert_eq!(
        public_origin(Some(" https://m.test// ")).as_deref(),
        Some("https://m.test")
    );
    assert_eq!(public_origin(Some("  ")), None);
    assert_eq!(public_origin(None), None);
}

#[tokio::test]
async fn ac_5a_fetcher_rejects_non_443_ports_with_test_origin() -> TestResult {
    let stub = Stub::start().await?;
    let fetcher = fetcher(None);
    fetcher.set_test_origin(Some(stub.origin.clone()));

    assert!(fetcher.fetch(CLIENT).await.is_some());
    let hits_before = stub.hits().len();
    assert!(
        fetcher
            .fetch("https://claude.ai:8443/oauth/mcp-oauth-client-metadata")
            .await
            .is_none()
    );
    assert_eq!(stub.hits().len(), hits_before);
    Ok(())
}
