//! Copies what the store has to the bucket every minute. A hosted Postgres
//! would never sleep with a write a minute; a bucket needs no compute.

use std::{collections::BTreeMap, io};

use actix_web::web::Data;
use ghcr_cache_core::{ClonePart, Reply, StoreAddress};
use tokio::sync::Mutex;

use crate::{bucket::Bucket, cache::Cache, clock::Clock, store::Store};

pub struct Cloner {
    cache: Data<Cache>,
    /// The copies as they were last sent.
    sent: Mutex<BTreeMap<&'static str, String>>,
}

impl Cloner {
    #[must_use]
    pub fn new(cache: Data<Cache>) -> Cloner {
        Cloner {
            cache,
            sent: Mutex::new(BTreeMap::new()),
        }
    }

    /// Fills a store that lost everything. One that has the totals is left
    /// as it is, and so is one that does not answer.
    pub async fn restore(&self) {
        if let Some((store, bucket)) = self.both()
            && let Err(error) = self.fill(store, bucket).await
        {
            eprintln!("losos-ghcr-cache: the store was not filled from its copy: {error}");
        }
    }

    /// Sends the parts that changed since the last time.
    pub async fn copy(&self) {
        if let Some((store, bucket)) = self.both()
            && let Err(error) = self.send(store, bucket).await
        {
            eprintln!("losos-ghcr-cache: the store was not copied: {error}");
        }
    }

    async fn send(&self, store: &StoreAddress, bucket: &Bucket) -> io::Result<()> {
        let mut sent = self.sent.lock().await;
        for part in ClonePart::all(self.cache.config(), Clock::now()) {
            let answers = Self::ask(store, part.questions()).await?;
            let Some(copy) = part.copy(&answers) else {
                continue;
            };
            if sent.get(part.object()) == Some(&copy) {
                continue;
            }
            let put = bucket.put(part.object(), copy.clone().into_bytes()).await;
            put.map_err(Bucket::error)?;
            sent.insert(part.object(), copy);
        }
        Ok(())
    }

    async fn fill(&self, store: &StoreAddress, bucket: &Bucket) -> io::Result<()> {
        let parts = ClonePart::all(self.cache.config(), Clock::now());
        let held = Self::ask(store, parts[0].questions()).await?;
        if held.iter().any(|answer| matches!(answer, Reply::Text(_))) {
            return Ok(());
        }
        for part in &parts {
            let copy = bucket.get(part.object()).await.map_err(Bucket::error)?;
            let commands = part.commands(&copy.unwrap_or_default());
            if !commands.is_empty() {
                Self::ask(store, &commands).await?;
            }
        }
        Ok(())
    }

    async fn ask(store: &StoreAddress, commands: &[Vec<String>]) -> io::Result<Vec<Reply>> {
        let words: Vec<Vec<&str>> = commands
            .iter()
            .map(|command| command.iter().map(String::as_str).collect())
            .collect();
        Store::ask(store, &words).await
    }

    fn both(&self) -> Option<(&StoreAddress, &Bucket)> {
        let store = self.cache.config().stores().totals()?;
        Some((store, self.cache.shelf()?.bucket()))
    }
}
