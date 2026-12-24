use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sqlx::postgres::PgListener;
use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;

use crate::modules::auth::ip_bucket;

const RECONNECT_DELAY: Duration = Duration::from_secs(1);
const DEFAULT_MAX_STREAMS: usize = 40;
const DEFAULT_MAX_STREAMS_PER_IP: usize = 4;
const BACKLOG: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LobbyCaps {
    pub total: usize,
    pub per_ip: usize,
}

impl Default for LobbyCaps {
    fn default() -> Self {
        Self {
            total: DEFAULT_MAX_STREAMS,
            per_ip: DEFAULT_MAX_STREAMS_PER_IP,
        }
    }
}

fn positive(raw: Option<String>, fallback: usize) -> usize {
    raw.and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|n| n.fract() == 0.0 && *n > 0.0)
        .map_or(fallback, |n| n as usize)
}

impl LobbyCaps {
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            total: positive(get("LOBBY_STREAM_MAX"), DEFAULT_MAX_STREAMS),
            per_ip: positive(get("LOBBY_STREAM_MAX_PER_IP"), DEFAULT_MAX_STREAMS_PER_IP),
        }
    }
}

#[derive(Default)]
struct Seats {
    caps: LobbyCaps,
    total: usize,
    by_ip: HashMap<String, usize>,
}

#[derive(Clone)]
pub struct Lobby {
    events: broadcast::Sender<String>,
    closing: watch::Sender<bool>,
    seats: Arc<Mutex<Seats>>,
}

impl Default for Lobby {
    fn default() -> Self {
        Self::new(LobbyCaps::default())
    }
}

pub struct Seat {
    pub events: broadcast::Receiver<String>,
    pub closing: watch::Receiver<bool>,
    seats: Arc<Mutex<Seats>>,
    bucket: String,
}

impl Drop for Seat {
    fn drop(&mut self) {
        if let Ok(mut seats) = self.seats.lock() {
            seats.total = seats.total.saturating_sub(1);
            let left = seats.by_ip.get(&self.bucket).copied().unwrap_or(1) - 1;
            if left == 0 {
                seats.by_ip.remove(&self.bucket);
            } else {
                seats.by_ip.insert(self.bucket.clone(), left);
            }
        }
    }
}

impl Lobby {
    pub fn new(caps: LobbyCaps) -> Self {
        Self {
            events: broadcast::Sender::new(BACKLOG),
            closing: watch::Sender::new(false),
            seats: Arc::new(Mutex::new(Seats {
                caps,
                ..Seats::default()
            })),
        }
    }

    pub fn set_caps(&self, caps: LobbyCaps) {
        if let Ok(mut seats) = self.seats.lock() {
            seats.caps = caps;
        }
    }

    pub fn join(&self, ip: Option<&str>) -> Option<Seat> {
        let bucket = ip_bucket(ip);
        let mut seats = self.seats.lock().ok()?;
        let mine = seats.by_ip.get(&bucket).copied().unwrap_or(0);
        if seats.total >= seats.caps.total || mine >= seats.caps.per_ip {
            return None;
        }
        seats.total += 1;
        seats.by_ip.insert(bucket.clone(), mine + 1);
        Some(Seat {
            events: self.events.subscribe(),
            closing: self.closing.subscribe(),
            seats: self.seats.clone(),
            bucket,
        })
    }

    pub fn close(&self) {
        self.closing.send_replace(true);
    }

    async fn relay(&self, url: &str) -> Result<(), sqlx::Error> {
        let mut listener = PgListener::connect(url).await?;
        listener.listen("lobby").await?;
        while let Some(notification) = listener.try_recv().await? {
            if !notification.payload().is_empty() {
                let _ = self.events.send(notification.payload().to_owned());
            }
        }
        Ok(())
    }

    pub fn listen(&self, url: String) -> JoinHandle<()> {
        let lobby = self.clone();
        tokio::spawn(async move {
            loop {
                let _ = lobby.relay(&url).await;
                tokio::time::sleep(RECONNECT_DELAY).await;
            }
        })
    }
}
