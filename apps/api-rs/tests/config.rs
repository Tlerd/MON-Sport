use std::collections::HashMap;

use monsport_api::Config;
use monsport_api::config::ConfigError;

fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |key| map.get(key).cloned()
}

#[test]
fn ac_5_config_defaults_to_loopback_port_3001_and_pilot_pool_sizes() {
    let config =
        Config::from_lookup(lookup(&[("DATABASE_URL", "postgresql://x/y")])).expect("config");
    assert_eq!(config.addr.to_string(), "127.0.0.1:3001");
    assert_eq!((config.pool_max, config.health_pool_max), (2, 1));
}

#[test]
fn ac_5a_config_rejects_missing_url_bad_port_and_oversized_pool() {
    assert_eq!(
        Config::from_lookup(lookup(&[])).unwrap_err(),
        ConfigError::MissingDatabaseUrl
    );
    let bad_port = lookup(&[("DATABASE_URL", "u"), ("RUST_PORT", "abc")]);
    assert_eq!(
        Config::from_lookup(bad_port).unwrap_err(),
        ConfigError::BadPort("abc".into())
    );
    let big_pool = lookup(&[("DATABASE_URL", "u"), ("RUST_POOL_MAX", "7")]);
    assert_eq!(
        Config::from_lookup(big_pool).unwrap_err(),
        ConfigError::BadPool("7".into())
    );
}

#[test]
fn ac_19_rust_listens_only_when_it_serves_the_lobby_stream() {
    use monsport_api::config::serves_lobby_stream;
    for routes in [
        None,
        Some(""),
        Some("/api/matches"),
        Some("/api/venues, /api/matches"),
    ] {
        assert!(serves_lobby_stream(routes), "{routes:?}");
    }
    for routes in [
        Some("/api/venues"),
        Some("/api/match"),
        Some("/api/matches/joined"),
    ] {
        assert!(!serves_lobby_stream(routes), "{routes:?}");
    }
}
