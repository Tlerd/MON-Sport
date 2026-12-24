pub mod authorize;
pub mod connections;
mod exchange;
pub mod fetcher;
mod form;
pub mod handlers;
pub mod helpers;
pub mod service;
pub mod token;

use std::sync::Arc;

pub use handlers::router;

use fetcher::ClientMetadataFetcher;

#[derive(Debug, Clone)]
pub struct OAuthState {
    pub public_origin: Option<Arc<str>>,
    pub fetcher: ClientMetadataFetcher,
}

impl OAuthState {
    pub fn new(public_origin: Option<&str>, cimd_hosts: Option<&str>) -> Self {
        Self {
            public_origin: helpers::public_origin(public_origin).map(Arc::from),
            fetcher: ClientMetadataFetcher::new(helpers::cimd_hosts(cimd_hosts)),
        }
    }
}

impl Default for OAuthState {
    fn default() -> Self {
        Self::new(None, None)
    }
}
