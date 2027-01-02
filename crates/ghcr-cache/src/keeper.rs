//! Keeps the totals in a store, so that a proxy that is stopped, moved or
//! replaced goes on counting where it was.

use std::{io, time::Duration};

use actix_web::{rt, web::Data};
use ghcr_cache_core::{Reply, StoreAddress};
use tokio::sync::Mutex;

use crate::{cache::Cache, clock::Clock, mirror::Mirror, store::Store};

/// What the store said when this proxy started.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Start {
    /// It has not answered yet.
    Unknown,
    /// It had no totals: the copy may know them.
    Empty,
    /// The totals, the last hour and the last day were read back.
    Restored,
}

/// Saves by adding: two proxies that run at once during an update do not
/// write over each other's totals.
pub struct Keeper {
    cache: Data<Cache>,
    start: Mutex<Start>,
    mirror: Option<Mirror>,
}

impl Keeper {
    /// # Errors
    /// Returns an error when the copy's address cannot be read.
    pub fn new(cache: Data<Cache>) -> io::Result<Keeper> {
        Ok(Keeper {
            mirror: Mirror::new(&cache)?,
            cache,
            start: Mutex::new(Start::Unknown),
        })
    }

    /// Saves every minute for as long as the server runs.
    pub fn start(keeper: Data<Keeper>) {
        rt::spawn(async move {
            loop {
                keeper.copy(false).await;
                rt::time::sleep(Duration::from_mins(1)).await;
                keeper.save().await;
            }
        });
    }

    /// Brings the copy up to date once an hour, or now when `leaving`. It is
    /// read back only when the store came up empty or there is none.
    pub async fn copy(&self, leaving: bool) {
        let start = *self.start.lock().await;
        let silent = start == Start::Unknown && self.cache.config().stores().totals().is_some();
        if let (Some(mirror), false) = (&self.mirror, silent) {
            let wanted = start != Start::Restored;
            mirror.keep(&self.cache, wanted, leaving).await;
        }
    }

    /// Adds what was counted since the last time and reads the totals back.
    /// The first time this restores them. A silent store changes nothing.
    pub async fn save(&self) {
        let Some(address) = self.cache.config().stores().totals() else {
            return;
        };
        let mut start = self.start.lock().await;
        match self.exchange(address, *start).await {
            Ok(answered) => *start = answered,
            Err(error) => eprintln!("losos-ghcr-cache: the totals were not saved: {error}"),
        }
    }

    async fn exchange(&self, address: &StoreAddress, start: Start) -> io::Result<Start> {
        let first = start == Start::Unknown;
        let key = self.cache.config().store_key("");
        let hour_key = self.cache.config().store_key(":hour");
        let now = Clock::now();
        let since = self.cache.counters().since().to_string();
        let hour = self.cache.minutes().to_save(now);
        let day_key = self.cache.config().store_key(":day");
        let day = self.cache.hours().to_save(now);
        let counts = self.cache.counters().to_save();
        let added = counts.map(|(_counter, _name, count)| count.to_string());

        let mut commands = vec![
            if first {
                vec!["HGET", &key, "since"]
            } else {
                vec!["HSET", &key, "since", &since]
            },
            if first {
                vec!["GET", &hour_key]
            } else {
                vec!["SET", &hour_key, &hour, "EX", "3600"]
            },
            if first {
                vec!["GET", &day_key]
            } else {
                vec!["SET", &day_key, &day, "EX", "86400"]
            },
        ];
        for ((_counter, name, _count), added) in counts.iter().zip(&added) {
            commands.push(vec!["HINCRBY", &key, name, added]);
        }
        let mut replies = Store::ask(address, &commands).await?.into_iter();

        let mut answered = if first { Start::Empty } else { start };
        if let Some(Reply::Text(since)) = replies.next() {
            answered = Start::Restored;
            let counters = self.cache.counters();
            counters.began(since.parse().unwrap_or(now).min(counters.since()));
        }
        if let (Some(Reply::Text(hour)), false) = (replies.next(), !first) {
            self.cache.minutes().restore(&hour);
        }
        if let (Some(Reply::Text(day)), false) = (replies.next(), !first) {
            self.cache.hours().restore(&day);
        }
        for ((counter, _name, count), reply) in counts.into_iter().zip(replies) {
            match reply {
                Reply::Number(total) => self.cache.counters().saved(counter, count, total),
                other => return Err(io::Error::other(format!("{other:?}"))),
            }
        }
        Ok(answered)
    }
}
