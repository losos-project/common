//! Keeps the totals in a store, so that a proxy that is stopped, moved or
//! replaced goes on counting where it was.

use std::{io, time::Duration};

use actix_web::{rt, web::Data};
use ghcr_cache_core::{Reply, StoreAddress};
use tokio::sync::Mutex;

use crate::{cache::Cache, clock::Clock, store::Store};

/// Saves by adding: two proxies that run at once during an update do not
/// write over each other's totals.
pub struct Keeper {
    cache: Data<Cache>,
    /// Whether the last hour was read back. Until then it is not written.
    restored: Mutex<bool>,
}

impl Keeper {
    #[must_use]
    pub fn new(cache: Data<Cache>) -> Keeper {
        Keeper {
            cache,
            restored: Mutex::new(false),
        }
    }

    /// Saves every minute for as long as the server runs.
    pub fn start(keeper: Data<Keeper>) {
        rt::spawn(async move {
            loop {
                rt::time::sleep(Duration::from_mins(1)).await;
                keeper.save().await;
            }
        });
    }

    /// Adds what was counted since the last time and reads the totals back.
    /// The first time this restores them. A silent store changes nothing.
    pub async fn save(&self) {
        let Some(address) = self.cache.config().store() else {
            return;
        };
        let mut restored = self.restored.lock().await;
        match self.exchange(address, *restored).await {
            Ok(()) => *restored = true,
            Err(error) => eprintln!("losos-ghcr-cache: the totals were not saved: {error}"),
        }
    }

    async fn exchange(&self, address: &StoreAddress, restored: bool) -> io::Result<()> {
        let key = format!("losos-ghcr-cache:{}", self.cache.config().repository());
        let hour_key = format!("{key}:hour");
        let now = Clock::now();
        let since = self.cache.counters().since().to_string();
        let hour = self.cache.minutes().to_save(now);
        let counts = self.cache.counters().to_save();
        let added = counts.map(|(_counter, _name, count)| count.to_string());

        let mut commands = vec![
            vec!["HSETNX", &key, "since", &since],
            vec!["HGET", &key, "since"],
            if restored {
                vec!["SET", &hour_key, &hour, "EX", "3600"]
            } else {
                vec!["GET", &hour_key]
            },
        ];
        for ((_counter, name, _count), added) in counts.iter().zip(&added) {
            commands.push(vec!["HINCRBY", &key, name, added]);
        }
        let mut replies = Store::ask(address, &commands).await?.into_iter().skip(1);

        if let Some(Reply::Text(since)) = replies.next() {
            self.cache.counters().began(since.parse().unwrap_or(now));
        }
        if let (Some(Reply::Text(hour)), false) = (replies.next(), restored) {
            self.cache.minutes().restore(&hour);
        }
        for ((counter, _name, count), reply) in counts.into_iter().zip(replies) {
            match reply {
                Reply::Number(total) => self.cache.counters().saved(counter, count, total),
                other => return Err(io::Error::other(format!("{other:?}"))),
            }
        }
        Ok(())
    }
}
