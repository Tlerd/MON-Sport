use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use web_push_native::jwt_simple::algorithms::ES256KeyPair;
use web_push_native::p256::PublicKey;

const PRIVATE_KEY_BYTES: usize = 32;

#[derive(Clone)]
pub struct Vapid {
    pub public_key: String,
    pub private_key: String,
    pub subject: String,
}

impl std::fmt::Debug for Vapid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Vapid([REDACTED])")
    }
}

pub fn decode_key(text: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(text.trim_end_matches('=')).ok()
}

impl Vapid {
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let read = |name: &str| {
            get(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        Some(Self {
            public_key: read("VAPID_PUBLIC_KEY")?,
            private_key: read("VAPID_PRIVATE_KEY")?,
            subject: read("VAPID_SUBJECT")?,
        })
    }

    pub fn key_pair(&self) -> Option<ES256KeyPair> {
        let bytes = decode_key(&self.private_key).filter(|b| b.len() == PRIVATE_KEY_BYTES)?;
        ES256KeyPair::from_bytes(&bytes).ok()
    }

    pub fn is_valid(&self) -> bool {
        let subject_ok = url::Url::parse(&self.subject)
            .is_ok_and(|url| matches!(url.scheme(), "https" | "mailto"));
        let public_ok = decode_key(&self.public_key)
            .is_some_and(|b| b.len() == 65 && PublicKey::from_sec1_bytes(&b).is_ok());
        subject_ok && public_ok && self.key_pair().is_some()
    }
}
