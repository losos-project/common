//! Fills the shelf in the background, and keeps its counts in the store.

use std::{io, time::Duration};

use actix_web::{rt, web::Data};
use ghcr_cache_core::{BucketRequest, Moment, Reply};

use crate::{
    bucket::Bucket, cache::Cache, clock::Clock, cloner::Cloner, registry::NarSource, shelf::Shelf,
    store::Store,
};

pub struct Stocker {
    cache: Data<Cache>,
}

impl Stocker {
    #[must_use]
    pub fn new(cache: Data<Cache>) -> Stocker {
        Stocker { cache }
    }

    /// Works for as long as the server runs: the traffic and the store's
    /// copy every minute, the choice every ten and the list of what is there
    /// every six hours.
    pub fn start(self, cloner: Data<Cloner>) {
        rt::spawn(async move {
            self.restore().await;
            let mut minute = 0u64;
            loop {
                self.step(minute.is_multiple_of(360), minute.is_multiple_of(10))
                    .await;
                cloner.copy().await;
                minute += 1;
                rt::time::sleep(Duration::from_mins(1)).await;
            }
        });
    }

    /// Reads back which NARs were asked for before this proxy started.
    pub async fn restore(&self) {
        let Some(kept) = self.cache.shelf() else {
            return;
        };
        let key = self.cache.config().store_key(":demand");
        match self.ask(&["GET", &key]).await {
            Ok(Reply::Text(saved)) => kept.restore_demand(&saved),
            Ok(_nothing) => {}
            Err(error) => Self::failed("the demand was not read", &error),
        }
    }

    /// One minute's work. `list` reads what the bucket has, and `choose`
    /// chooses again and fetches what is missing.
    pub async fn step(&self, list: bool, choose: bool) {
        let Some(kept) = self.cache.shelf() else {
            return;
        };
        if let Err(error) = self.save_traffic(kept).await {
            Self::failed("the bucket's traffic was not saved", &error);
        }
        let answers = if list {
            Self::list(kept).await
        } else {
            kept.bucket().list("", 1).await.map(|_one| ())
        };
        kept.set_open(answers.is_ok());
        if let Err(error) = answers {
            return Self::failed("the bucket did not answer", &error.without_url());
        }
        if choose {
            self.save_demand(kept).await;
            self.stock(kept).await;
        }
    }

    /// Saves what would be lost when the proxy stops.
    pub async fn leave(&self) {
        if let Some(kept) = self.cache.shelf() {
            let _ = self.save_traffic(kept).await;
            self.save_demand(kept).await;
        }
    }

    async fn list(kept: &Shelf) -> reqwest::Result<()> {
        let mut objects: Vec<(String, u64)> = Vec::new();
        loop {
            let after = objects.last().map_or("", |(object, _size)| object.as_str());
            let page = kept.bucket().list(after, 1000).await?;
            let last = page.len() < 1000;
            objects.extend(page);
            if last {
                kept.listed(&objects);
                return Ok(());
            }
        }
    }

    /// Fetches one NAR at a time, with a pause after each: the clients of
    /// this small host come first.
    async fn stock(&self, kept: &Shelf) {
        let mut added = 0;
        for hash in kept.choose() {
            match self.fetch(kept, &hash).await {
                Ok(true) => added += 1,
                Ok(false) => continue,
                Err(error) => {
                    Self::failed("a NAR did not reach the bucket", &error);
                    break;
                }
            }
            if added == 500 {
                break;
            }
            rt::time::sleep(Duration::from_millis(200)).await;
        }
        if added > 0 {
            eprintln!("losos-ghcr-cache: {added} NARs added to the bucket");
        }
    }

    /// True when the NAR was not in the bucket and is now.
    async fn fetch(&self, kept: &Shelf, hash: &str) -> io::Result<bool> {
        let Ok(Some(nar)) = self.cache.artifact(hash).await else {
            return Ok(false);
        };
        let digest = nar.nar_digest();
        if kept.holds(digest) || !kept.has_room(nar.nar_size()) {
            return Ok(false);
        }
        let source = self.cache.registry().nar(digest, false).await;
        let Ok(NarSource::Stream(answer)) = source else {
            return Ok(false);
        };
        let bytes = answer.bytes().await.map_err(Bucket::error)?.to_vec();
        if format!("sha256:{}", Bucket::hash(&bytes)) != digest {
            return Err(io::Error::other("the registry sent other bytes"));
        }
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let put = kept.bucket().put(&BucketRequest::nar(digest), bytes).await;
        put.map_err(Bucket::error)?;
        kept.put_in(digest, size);
        Ok(true)
    }

    /// Adds, as the totals do: two proxies that run at once count together.
    async fn save_traffic(&self, kept: &Shelf) -> io::Result<()> {
        let key = self.cache.config().store_key(":traffic");
        let (month, sent) = (Moment::at(Clock::now()).month(), kept.uncounted());
        match self
            .ask(&["HINCRBY", &key, &month, &sent.to_string()])
            .await?
        {
            Reply::Number(total) => kept.counted(month, sent, total),
            other => return Err(io::Error::other(format!("{other:?}"))),
        }
        Ok(())
    }

    /// The counts are a guess at the future: the last to save them wins.
    async fn save_demand(&self, kept: &Shelf) {
        let key = self.cache.config().store_key(":demand");
        let saved = kept.demand_to_save();
        if let Err(error) = self.ask(&["SET", &key, &saved, "EX", "604800"]).await {
            Self::failed("the demand was not saved", &error);
        }
    }

    async fn ask(&self, command: &[&str]) -> io::Result<Reply> {
        let Some(store) = self.cache.config().stores().totals() else {
            return Ok(Reply::Nothing);
        };
        let replies = Store::ask(store, &[command.to_vec()]).await?;
        Ok(replies.into_iter().next().unwrap_or(Reply::Nothing))
    }

    fn failed(what: &str, error: &dyn std::error::Error) {
        eprintln!("losos-ghcr-cache: {what}: {error}");
    }
}
