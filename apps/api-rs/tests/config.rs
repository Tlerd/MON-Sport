use std::collections::HashMap;

use monsport_api::Config;
use monsport_api::config::ConfigError;
use monsport_api::modules::otp::OtpProvider;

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
    let bad_env_port = lookup(&[("DATABASE_URL", "u"), ("PORT", "bad")]);
    assert_eq!(
        Config::from_lookup(bad_env_port).unwrap_err(),
        ConfigError::BadPort("bad".into())
    );
}

#[test]
fn ac_5b_config_uses_port_when_rust_port_is_unset_and_reads_dist_dirs() {
    use std::path::PathBuf;

    let front = Config::from_lookup(lookup(&[("DATABASE_URL", "u"), ("PORT", "8080")]))
        .expect("front config");
    assert_eq!(front.addr.to_string(), "0.0.0.0:8080");

    let strangler = Config::from_lookup(lookup(&[
        ("DATABASE_URL", "u"),
        ("PORT", "8080"),
        ("RUST_PORT", "3001"),
    ]))
    .expect("strangler config");
    assert_eq!(strangler.addr.to_string(), "127.0.0.1:3001");

    let explicit_host = Config::from_lookup(lookup(&[
        ("DATABASE_URL", "u"),
        ("PORT", "8080"),
        ("RUST_HOST", "127.0.0.1"),
    ]))
    .expect("explicit host");
    assert_eq!(explicit_host.addr.to_string(), "127.0.0.1:8080");

    let dists = Config::from_lookup(lookup(&[
        ("DATABASE_URL", "u"),
        ("WEB_DIST", "/app/apps/web/dist"),
        ("MOBILE_DIST", ""),
    ]))
    .expect("dist config");
    assert_eq!(dists.web_dist, Some(PathBuf::from("/app/apps/web/dist")));
    assert_eq!(dists.mobile_dist, None);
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

#[test]
fn ac_34_production_refuses_the_dev_otp_provider() {
    let secret = "s".repeat(32);
    let dev = [
        ("DATABASE_URL", "u"),
        ("NODE_ENV", "production"),
        ("SESSION_SECRET", secret.as_str()),
        ("OTP_PROVIDER", "dev"),
    ];
    let error = Config::from_lookup(lookup(&dev)).unwrap_err();
    assert_eq!(error, ConfigError::DevOtpInProduction);
    assert_eq!(
        error.to_string(),
        "OTP_PROVIDER must not be dev in production."
    );
    assert!(Config::from_lookup(lookup(&[("DATABASE_URL", "u"), ("OTP_PROVIDER", "dev")])).is_ok());
}

#[test]
fn ac_34a_esms_needs_all_three_credentials() {
    let base = [("DATABASE_URL", "u"), ("OTP_PROVIDER", "esms")];
    let keys = ["ESMS_API_KEY", "ESMS_SECRET_KEY", "ESMS_BRANDNAME"];
    for missing in keys {
        let mut pairs = base.to_vec();
        pairs.extend(
            keys.iter()
                .filter(|key| **key != missing)
                .map(|key| (*key, "x")),
        );
        assert_eq!(
            Config::from_lookup(lookup(&pairs)).unwrap_err(),
            ConfigError::MissingEsmsConfig,
            "{missing}"
        );
    }
    let mut all = base.to_vec();
    all.extend(keys.map(|key| (key, "hidden-value")));
    let config = Config::from_lookup(lookup(&all)).expect("config");
    assert!(matches!(config.otp.provider, OtpProvider::Esms(_)));
    assert!(!format!("{config:?}").contains("hidden-value"));
}

#[test]
fn ac_43_the_daily_cap_reads_like_nestjs() {
    for (raw, cap) in [
        (None, 200.0),
        (Some(""), 200.0),
        (Some("0"), 200.0),
        (Some("abc"), 200.0),
        (Some("inf"), 200.0),
        (Some(" 2 "), 2.0),
    ] {
        let mut pairs = vec![("DATABASE_URL", "u")];
        pairs.extend(raw.map(|value| ("OTP_DAILY_CAP", value)));
        let config = Config::from_lookup(lookup(&pairs)).expect("config");
        assert_eq!(config.otp.daily_cap, cap, "{raw:?}");
    }
}

#[test]
fn ac_20_a_partial_google_config_stops_the_server() {
    let keys = [
        "GOOGLE_CLIENT_ID",
        "GOOGLE_CLIENT_SECRET",
        "GOOGLE_REDIRECT_URI",
    ];
    for missing in keys {
        let mut pairs = vec![("DATABASE_URL", "u")];
        pairs.extend(
            keys.iter()
                .filter(|key| **key != missing)
                .map(|key| (*key, "x")),
        );
        assert_eq!(
            Config::from_lookup(lookup(&pairs)).unwrap_err(),
            ConfigError::PartialGoogleConfig,
            "{missing}"
        );
    }
    let only_blank = [("DATABASE_URL", "u"), ("GOOGLE_CLIENT_ID", "  ")];
    let config = Config::from_lookup(lookup(&only_blank)).expect("config");
    assert!(!config.google.enabled);

    let mut all = vec![("DATABASE_URL", "u")];
    all.extend(keys.map(|key| (key, "hidden-value")));
    let config = Config::from_lookup(lookup(&all)).expect("config");
    assert!(config.google.enabled);
    assert!(matches!(config.otp.provider, OtpProvider::Unset));
    all.push(("OTP_PROVIDER", "dev"));
    let config = Config::from_lookup(lookup(&all)).expect("config");
    assert!(config.google.enabled);
    assert!(matches!(config.otp.provider, OtpProvider::Dev));
    assert_eq!(config.google.client_secret, "hidden-value");
    assert!(!format!("{:?}", config.google).contains("client_secret: \"hidden-value\""));
}

#[test]
fn ac_1_google_is_enabled_with_only_three_google_vars_and_empty_otp_provider() {
    let config = Config::from_lookup(lookup(&[
        ("DATABASE_URL", "u"),
        ("GOOGLE_CLIENT_ID", "id"),
        ("GOOGLE_CLIENT_SECRET", "sec"),
        ("GOOGLE_REDIRECT_URI", "https://example.com/cb"),
        ("OTP_PROVIDER", ""),
    ]))
    .expect("config");
    assert!(config.google.enabled);
    assert!(matches!(config.otp.provider, OtpProvider::Unset));
}

#[test]
fn ac_1_otp_provider_skips_only_when_unset_or_blank_and_keeps_unknown_required() {
    for blank in [None, Some(""), Some("   \t\n  ")] {
        let mut pairs = vec![("DATABASE_URL", "u")];
        pairs.extend(blank.map(|value| ("OTP_PROVIDER", value)));
        let config = Config::from_lookup(lookup(&pairs)).expect("config");
        assert!(
            matches!(config.otp.provider, OtpProvider::Unset),
            "{blank:?}"
        );
    }
    for typo in ["esms-typo", "DEV", " esms ", "zalo"] {
        let config = Config::from_lookup(lookup(&[("DATABASE_URL", "u"), ("OTP_PROVIDER", typo)]))
            .expect("config");
        assert!(
            matches!(config.otp.provider, OtpProvider::Unknown),
            "{typo}"
        );
    }
}
