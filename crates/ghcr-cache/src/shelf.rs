//! The NARs asked for most, kept in a bucket. They are sent from there when
//! no link into the registry's storage is at hand, so that nobody waits for
//! the registry.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Mutex, MutexGuard, PoisonError},
};

use ghcr_cache_core::{Allowance, Artifact, Config, Demand, Moment};

use crate::{bucket::Bucket, clock::Clock};

/// What decides whether a download goes to the bucket.
struct State {
    demand: Demand,
    /// The hashes likely to be asked for next.
    wanted: BTreeSet<String>,
    /// The digests in the bucket, with their sizes.
    held: BTreeMap<String, u64>,
    month: String,
    /// What left this month: as the store has it, and since.
    counted: u64,
    uncounted: u64,
    /// Whether the bucket answers and this month's traffic is known.
    open: bool,
}

pub(crate) struct Shelf {
    bucket: Bucket,
    allowance: Allowance,
    state: Mutex<State>,
}

impl Shelf {
    /// None without a bucket, or without a store to remember its traffic: a
    /// proxy that forgets it would go over the month's limit.
    pub(crate) fn new(config: &Config) -> reqwest::Result<Option<Shelf>> {
        let (Some(address), Some(_store)) = (config.stores().bucket(), config.stores().totals())
        else {
            return Ok(None);
        };
        Ok(Some(Shelf {
            bucket: Bucket::new(address)?,
            allowance: config.stores().bucket_traffic(),
            state: Mutex::new(State {
                demand: Demand::new(20_000, Clock::now()),
                wanted: BTreeSet::new(),
                held: BTreeMap::new(),
                month: String::new(),
                counted: 0,
                uncounted: 0,
                open: false,
            }),
        }))
    }

    pub(crate) fn bucket(&self) -> &Bucket {
        &self.bucket
    }

    /// Counts a download. When a link is `wanted`, gives one if the bucket
    /// has the NAR and may still send it.
    pub(crate) fn asked(&self, hash: &str, nar: &Artifact, wanted: bool) -> Option<String> {
        let (now, size) = (Clock::now(), nar.nar_size());
        let mut state = self.state();
        state.demand.add(hash, size, now);
        let used = state.counted + state.uncounted;
        let sends = wanted
            && state.open
            && state.month == Moment::at(now).month()
            && state.wanted.contains(hash)
            && state.held.contains_key(Self::name(nar.nar_digest()))
            && self.allowance.covers(used, size, now);
        if !sends {
            return None;
        }
        state.uncounted += size;
        drop(state);
        Some(self.bucket.link(nar.nar_digest()))
    }

    /// Chooses again what is worth a place, and says what is.
    pub(crate) fn choose(&self) -> Vec<String> {
        let mut state = self.state();
        let daily = self.allowance.daily();
        let wanted = state.demand.likeliest(daily, 1_000_000, Clock::now());
        state.wanted = wanted.iter().cloned().collect();
        wanted
    }

    pub(crate) fn holds(&self, digest: &str) -> bool {
        self.state().held.contains_key(Self::name(digest))
    }

    /// Whether there is room for `size` bytes more: the free plan of a
    /// hosted bucket ends at 5 GB.
    pub(crate) fn has_room(&self, size: u64) -> bool {
        self.state().held.values().sum::<u64>() + size <= 4_000_000_000
    }

    pub(crate) fn put_in(&self, digest: &str, size: u64) {
        let name = Self::name(digest).to_string();
        self.state().held.insert(name, size);
    }

    /// Takes what a list of the bucket's objects says, in place of what was
    /// known.
    pub(crate) fn listed(&self, objects: &[(String, u64)]) {
        self.state().held = objects
            .iter()
            .filter_map(|(object, size)| Some((object.strip_prefix("nar/")?.to_string(), *size)))
            .collect();
    }

    pub(crate) fn set_open(&self, open: bool) {
        let mut state = self.state();
        state.open = open && !state.month.is_empty();
    }

    /// What left since the store was last told.
    pub(crate) fn uncounted(&self) -> u64 {
        self.state().uncounted
    }

    /// The store added `sent` to what left in `month`, and has `total` now.
    pub(crate) fn counted(&self, month: String, sent: u64, total: u64) {
        let mut state = self.state();
        state.month = month;
        state.counted = total;
        state.uncounted = state.uncounted.saturating_sub(sent);
    }

    pub(crate) fn demand_to_save(&self) -> String {
        self.state().demand.to_save(2_000)
    }

    pub(crate) fn restore_demand(&self, saved: &str) {
        self.state().demand.restore(saved, Clock::now());
    }

    fn name(digest: &str) -> &str {
        digest.trim_start_matches("sha256:")
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
