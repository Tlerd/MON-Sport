use crate::config::ConfigError;

const ESMS_URL: &str = "https://rest.esms.vn/MainService.svc/json/SendMultipleMessage_V4_post_json";
const DEFAULT_DAILY_CAP: f64 = 200.0;

#[derive(Clone)]
pub struct EsmsCredentials {
    pub api_key: String,
    pub secret_key: String,
    pub brandname: String,
    #[cfg(feature = "test-hooks")]
    test_endpoint: Option<String>,
}

impl EsmsCredentials {
    pub fn new(api_key: &str, secret_key: &str, brandname: &str) -> Self {
        Self {
            api_key: api_key.to_owned(),
            secret_key: secret_key.to_owned(),
            brandname: brandname.to_owned(),
            #[cfg(feature = "test-hooks")]
            test_endpoint: None,
        }
    }

    #[cfg(feature = "test-hooks")]
    pub fn with_endpoint(mut self, url: &str) -> Self {
        self.test_endpoint = Some(url.to_owned());
        self
    }

    #[cfg(not(feature = "test-hooks"))]
    pub(crate) fn endpoint(&self) -> &str {
        ESMS_URL
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn endpoint(&self) -> &str {
        self.test_endpoint.as_deref().unwrap_or(ESMS_URL)
    }
}

#[derive(Clone)]
pub enum OtpProvider {
    Esms(EsmsCredentials),
    Dev,
    Unset,
    Unknown,
}

#[derive(Clone)]
pub struct OtpConfig {
    pub provider: OtpProvider,
    pub daily_cap: f64,
}

impl Default for OtpConfig {
    fn default() -> Self {
        Self {
            provider: OtpProvider::Unset,
            daily_cap: DEFAULT_DAILY_CAP,
        }
    }
}

impl std::fmt::Debug for OtpConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let provider = match self.provider {
            OtpProvider::Esms(_) => "esms [REDACTED]",
            OtpProvider::Dev => "dev",
            OtpProvider::Unset => "unset",
            OtpProvider::Unknown => "unknown",
        };
        f.debug_struct("OtpConfig")
            .field("provider", &provider)
            .field("daily_cap", &self.daily_cap)
            .finish()
    }
}

fn daily_cap(raw: Option<String>) -> f64 {
    raw.and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|cap| cap.is_finite() && *cap != 0.0)
        .unwrap_or(DEFAULT_DAILY_CAP)
}

impl OtpConfig {
    pub fn from_lookup(
        get: &impl Fn(&str) -> Option<String>,
        is_production: bool,
    ) -> Result<Self, ConfigError> {
        let name = get("OTP_PROVIDER");
        if is_production && name.as_deref() == Some("dev") {
            return Err(ConfigError::DevOtpInProduction);
        }
        let provider = match name.as_deref() {
            Some("esms") => {
                let required = |key: &str| {
                    get(key)
                        .filter(|value| !value.is_empty())
                        .ok_or(ConfigError::MissingEsmsConfig)
                };
                OtpProvider::Esms(EsmsCredentials::new(
                    &required("ESMS_API_KEY")?,
                    &required("ESMS_SECRET_KEY")?,
                    &required("ESMS_BRANDNAME")?,
                ))
            }
            Some("dev") => OtpProvider::Dev,
            Some(value) if !value.trim().is_empty() => OtpProvider::Unknown,
            _ => OtpProvider::Unset,
        };
        Ok(Self {
            provider,
            daily_cap: daily_cap(get("OTP_DAILY_CAP")),
        })
    }
}
