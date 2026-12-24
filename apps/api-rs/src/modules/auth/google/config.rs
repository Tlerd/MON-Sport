use crate::config::ConfigError;
use crate::shared::account::js_trim;

#[derive(Clone, Default)]
pub struct GoogleConfig {
    pub enabled: bool,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

impl std::fmt::Debug for GoogleConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GoogleConfig")
            .field("enabled", &self.enabled)
            .field("client_id", &self.client_id)
            .field("client_secret", &"[REDACTED]")
            .field("redirect_uri", &self.redirect_uri)
            .finish()
    }
}

impl GoogleConfig {
    pub fn from_lookup(get: &impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let value = |key: &str| {
            get(key)
                .map(|raw| js_trim(&raw).to_owned())
                .unwrap_or_default()
        };
        let client_id = value("GOOGLE_CLIENT_ID");
        let client_secret = value("GOOGLE_CLIENT_SECRET");
        let redirect_uri = value("GOOGLE_REDIRECT_URI");
        let set = [&client_id, &client_secret, &redirect_uri]
            .iter()
            .filter(|part| !part.is_empty())
            .count();
        if set != 0 && set != 3 {
            return Err(ConfigError::PartialGoogleConfig);
        }
        Ok(Self {
            enabled: set == 3 && !value("OTP_PROVIDER").is_empty(),
            client_id,
            client_secret,
            redirect_uri,
        })
    }
}
