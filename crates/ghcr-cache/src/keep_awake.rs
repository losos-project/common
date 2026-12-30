//! Asks the proxy's own public address while the settings say so.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use actix_web::rt;
use ghcr_cache_core::{Config, KeepAlive};
use reqwest::{Client, StatusCode};

/// Render, for one, stops a free service after 15 minutes without a request
/// from outside.
pub struct KeepAwake {
    client: Client,
    keep_alive: KeepAlive,
}

impl KeepAwake {
    /// # Errors
    /// Returns an error when the HTTP client cannot be built.
    pub fn new(config: &Config) -> reqwest::Result<KeepAwake> {
        Ok(KeepAwake {
            client: Client::builder()
                .user_agent("losos-ghcr-cache")
                .timeout(Duration::from_secs(30))
                .build()?,
            keep_alive: config.keep_alive().clone(),
        })
    }

    /// Asks every 10 minutes for as long as the server runs.
    pub fn start(self) {
        rt::spawn(async move {
            loop {
                rt::time::sleep(Duration::from_mins(10)).await;
                let now = SystemTime::now().duration_since(UNIX_EPOCH);
                self.ask(now.unwrap_or_default().as_secs()).await;
            }
        });
    }

    /// What the address answered, or None when it was not asked or silent.
    pub async fn ask(&self, now: u64) -> Option<StatusCode> {
        let question = self.client.get(self.keep_alive.address(now)?).send();
        match question.await {
            Ok(answer) => Some(answer.status()),
            Err(error) => {
                eprintln!("losos-ghcr-cache: the keepalive failed: {error}");
                None
            }
        }
    }
}
