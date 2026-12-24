use std::sync::{Arc, OnceLock};
use std::time::Duration;

use reqwest::header::ACCEPT;
use reqwest::redirect::Policy;
use serde::Deserialize;
use serde_json::Value;
use url::Url;

use super::config::GoogleConfig;

const DISCOVERY_URL: &str = "https://accounts.google.com/.well-known/openid-configuration";
const ISSUER: &str = "https://accounts.google.com/";
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Deserialize)]
pub struct Provider {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    #[serde(default)]
    pub id_token_signing_alg_values_supported: Value,
    #[serde(default)]
    pub authorization_response_iss_parameter_supported: Value,
}

#[cfg(not(feature = "test-hooks"))]
fn is_allowed_scheme(scheme: &str) -> bool {
    scheme == "https"
}

#[cfg(feature = "test-hooks")]
fn is_allowed_scheme(scheme: &str) -> bool {
    matches!(scheme, "https" | "http")
}

fn is_endpoint(value: &str) -> bool {
    Url::parse(value).is_ok_and(|url| is_allowed_scheme(url.scheme()))
}

impl Provider {
    fn is_google(&self) -> bool {
        Url::parse(&self.issuer).is_ok_and(|url| url.as_str() == ISSUER)
            && is_endpoint(&self.authorization_endpoint)
            && is_endpoint(&self.token_endpoint)
    }
}

pub(super) fn http_client() -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .redirect(Policy::none())
        .no_proxy()
        .timeout(HTTP_TIMEOUT)
        .build()
        .ok()
}

async fn discover(url: &str) -> Option<Arc<Provider>> {
    let response = http_client()?
        .get(url)
        .header(ACCEPT, "application/json")
        .send()
        .await
        .ok()?;
    if response.status() != reqwest::StatusCode::OK {
        return None;
    }
    let provider: Provider = serde_json::from_slice(&response.bytes().await.ok()?).ok()?;
    provider.is_google().then(|| Arc::new(provider))
}

pub(super) struct Setup {
    pub(super) config: GoogleConfig,
    provider: OnceLock<Arc<Provider>>,
    #[cfg(feature = "test-hooks")]
    discovery_url: Option<String>,
}

impl Setup {
    fn new(config: GoogleConfig) -> Self {
        Self {
            config,
            provider: OnceLock::new(),
            #[cfg(feature = "test-hooks")]
            discovery_url: None,
        }
    }

    #[cfg(not(feature = "test-hooks"))]
    fn discovery_url(&self) -> &str {
        DISCOVERY_URL
    }

    #[cfg(feature = "test-hooks")]
    fn discovery_url(&self) -> &str {
        self.discovery_url.as_deref().unwrap_or(DISCOVERY_URL)
    }

    pub(super) async fn provider(&self) -> Option<Arc<Provider>> {
        if let Some(known) = self.provider.get() {
            return Some(known.clone());
        }
        let found = discover(self.discovery_url()).await?;
        Some(self.provider.get_or_init(|| found).clone())
    }
}

#[cfg(feature = "test-hooks")]
pub struct TestSetup {
    pub config: GoogleConfig,
    pub provider: Option<Provider>,
    pub discovery_url: Option<String>,
}

#[derive(Clone)]
pub struct GoogleState {
    setup: Arc<Setup>,
    #[cfg(feature = "test-hooks")]
    test_setup: Arc<std::sync::Mutex<Option<Arc<Setup>>>>,
}

impl Default for GoogleState {
    fn default() -> Self {
        Self::new(GoogleConfig::default())
    }
}

impl GoogleState {
    pub fn new(config: GoogleConfig) -> Self {
        Self {
            setup: Arc::new(Setup::new(config)),
            #[cfg(feature = "test-hooks")]
            test_setup: Arc::default(),
        }
    }

    #[cfg(not(feature = "test-hooks"))]
    pub(super) fn setup(&self) -> Arc<Setup> {
        self.setup.clone()
    }

    #[cfg(feature = "test-hooks")]
    pub(super) fn setup(&self) -> Arc<Setup> {
        let test = self.test_setup.lock().ok().and_then(|test| test.clone());
        test.unwrap_or_else(|| self.setup.clone())
    }

    #[cfg(feature = "test-hooks")]
    pub fn set_test_setup(&self, test: Option<TestSetup>) {
        let setup = test.map(|test| {
            let provider = OnceLock::new();
            if let Some(known) = test.provider {
                provider.get_or_init(|| Arc::new(known));
            }
            Arc::new(Setup {
                config: test.config,
                provider,
                discovery_url: test.discovery_url,
            })
        });
        if let Ok(mut current) = self.test_setup.lock() {
            *current = setup;
        }
    }
}
