use std::sync::Arc;
use std::time::Duration;

use reqwest::header::{ACCEPT, ACCEPT_ENCODING, USER_AGENT};
use reqwest::redirect::Policy;
use serde_json::Value;
use url::Url;

use super::helpers::js_length;

const MAX_BYTES: usize = 10_240;
const TIMEOUT: Duration = Duration::from_millis(5000);
const MAX_NAME: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientMetadata {
    pub client_name: String,
    pub redirect_uris: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ClientMetadataFetcher {
    hosts: Arc<[String]>,
    #[cfg(feature = "test-hooks")]
    test_origin: Arc<std::sync::Mutex<Option<String>>>,
}

impl ClientMetadataFetcher {
    pub fn new(hosts: Vec<String>) -> Self {
        Self {
            hosts: hosts.into(),
            #[cfg(feature = "test-hooks")]
            test_origin: Arc::default(),
        }
    }

    fn allowed_url(&self, client_id: &str) -> Option<Url> {
        let url = Url::parse(client_id).ok()?;
        let host = url.host_str()?.to_lowercase();
        let allowed = url.scheme() == "https"
            && url.port().is_none_or(|port| port == 443)
            && url.username().is_empty()
            && url.password().is_none_or(str::is_empty)
            && self.hosts.contains(&host);
        allowed.then_some(url)
    }

    pub fn is_allowed(&self, client_id: &str) -> bool {
        self.allowed_url(client_id).is_some()
    }

    pub async fn fetch(&self, client_id: &str) -> Option<ClientMetadata> {
        let url = self.allowed_url(client_id)?;
        let body = download(self.target(url)?).await?;
        parse_metadata(client_id, &body)
    }

    #[cfg(not(feature = "test-hooks"))]
    fn target(&self, url: Url) -> Option<Url> {
        Some(url)
    }

    #[cfg(feature = "test-hooks")]
    fn target(&self, url: Url) -> Option<Url> {
        let origin = self.test_origin.lock().ok()?.clone();
        let Some(origin) = origin else {
            return Some(url);
        };
        let mut stub = Url::parse(&origin).ok()?;
        stub.set_path(url.path());
        stub.set_query(url.query());
        Some(stub)
    }

    #[cfg(feature = "test-hooks")]
    pub fn set_test_origin(&self, origin: Option<String>) {
        if let Ok(mut guard) = self.test_origin.lock() {
            *guard = origin;
        }
    }
}

async fn download(url: Url) -> Option<Vec<u8>> {
    let client = reqwest::Client::builder()
        .redirect(Policy::none())
        .no_proxy()
        .timeout(TIMEOUT)
        .build()
        .ok()?;
    let mut response = client
        .get(url)
        .header(ACCEPT, "*/*")
        .header(ACCEPT_ENCODING, "identity")
        .header(USER_AGENT, "client-metadata-fetcher/1.0")
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if body.len() + chunk.len() > MAX_BYTES {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    Some(body)
}

pub fn parse_metadata(client_id: &str, body: &[u8]) -> Option<ClientMetadata> {
    let document: Value = serde_json::from_str(&String::from_utf8_lossy(body)).ok()?;
    let record = document.as_object()?;
    if record.get("client_id")?.as_str()? != client_id {
        return None;
    }
    let redirect_uris = record
        .get("redirect_uris")?
        .as_array()?
        .iter()
        .map(|uri| uri.as_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()?;
    let method = record.get("token_endpoint_auth_method");
    if method.is_some_and(|method| method.as_str() != Some("none")) {
        return None;
    }
    let client_name = match record.get("client_name") {
        None => host_with_port(client_id)?,
        Some(name) => {
            let name = name.as_str()?;
            let control = name.chars().any(|c| c.is_ascii_control());
            if control || !(1..=MAX_NAME).contains(&js_length(name)) {
                return None;
            }
            name.to_owned()
        }
    };
    Some(ClientMetadata {
        client_name,
        redirect_uris,
    })
}

pub fn host_with_port(url: &str) -> Option<String> {
    let url = Url::parse(url).ok()?;
    let host = url.host_str()?;
    Some(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    })
}
