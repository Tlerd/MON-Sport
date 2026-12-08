use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use axum::http::StatusCode;
use rand::RngCore;
use rand::rngs::OsRng;
use tokio::sync::Semaphore;

use crate::error::AppError;

const MEMORY_COST: u32 = 19_456;
const TIME_COST: u32 = 2;
const PARALLELISM: u32 = 1;
const OUTPUT_LEN: usize = 32;
const MAX_CONCURRENT_ARGON2: usize = 4;

static DUMMY_HASH: LazyLock<Result<String, String>> = LazyLock::new(|| {
    let mut secret = [0u8; 32];
    OsRng.fill_bytes(&mut secret);
    hash_sync(&hex::encode(secret))
});

fn argon2_hasher() -> Result<Argon2<'static>, String> {
    let params = Params::new(MEMORY_COST, TIME_COST, PARALLELISM, Some(OUTPUT_LEN))
        .map_err(|err| err.to_string())?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

fn hash_sync(password: &str) -> Result<String, String> {
    let hasher = argon2_hasher()?;
    let mut salt_bytes = [0u8; 16];
    OsRng.fill_bytes(&mut salt_bytes);
    let salt = SaltString::encode_b64(&salt_bytes).map_err(|err| err.to_string())?;
    let ph = hasher
        .hash_password(password.as_bytes(), &salt)
        .map_err(|err| err.to_string())?;
    Ok(ph.to_string())
}

fn verify_sync(password_hash: &str, password: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(password_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[derive(Clone, Debug)]
pub struct Passwords {
    semaphore: Arc<Semaphore>,
    hash_calls: Arc<AtomicUsize>,
    verify_calls: Arc<AtomicUsize>,
}

impl Default for Passwords {
    fn default() -> Self {
        Self::new()
    }
}

impl Passwords {
    pub fn new() -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(MAX_CONCURRENT_ARGON2)),
            hash_calls: Arc::new(AtomicUsize::new(0)),
            verify_calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn warm(&self) -> Result<(), String> {
        DUMMY_HASH.as_ref().map(|_| ()).map_err(Clone::clone)
    }

    pub fn hash_calls(&self) -> usize {
        self.hash_calls.load(Ordering::Relaxed)
    }

    pub fn verify_calls(&self) -> usize {
        self.verify_calls.load(Ordering::Relaxed)
    }

    pub fn reset_calls(&self) {
        self.hash_calls.store(0, Ordering::Relaxed);
        self.verify_calls.store(0, Ordering::Relaxed);
    }

    pub async fn hash(&self, password: &str) -> Result<String, AppError> {
        self.hash_calls.fetch_add(1, Ordering::Relaxed);
        let permit =
            self.semaphore.clone().acquire_owned().await.map_err(|_| {
                AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Hasher closed")
            })?;
        let owned = password.to_owned();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            hash_sync(&owned)
        })
        .await
        .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Hash task failed"))?
        .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Hash failed"))
    }

    pub async fn verify(&self, password_hash: &str, password: &str) -> Result<bool, AppError> {
        self.verify_calls.fetch_add(1, Ordering::Relaxed);
        let permit =
            self.semaphore.clone().acquire_owned().await.map_err(|_| {
                AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Hasher closed")
            })?;
        let owned_hash = password_hash.to_owned();
        let owned_pw = password.to_owned();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            verify_sync(&owned_hash, &owned_pw)
        })
        .await
        .map_err(|_| AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Verify task failed"))
    }

    pub async fn verify_or_dummy(
        &self,
        password_hash: Option<&str>,
        password: &str,
    ) -> Result<bool, AppError> {
        let dummy = DUMMY_HASH.as_ref().map_err(|_| {
            AppError::message(StatusCode::INTERNAL_SERVER_ERROR, "Hasher init failed")
        })?;
        let target = password_hash.unwrap_or(dummy.as_str());
        let matched = self.verify(target, password).await?;
        Ok(matched && password_hash.is_some())
    }
}
