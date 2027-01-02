//! What the proxy answered since its totals began.

use alloc::{
    format,
    string::{String, ToString},
};
use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};

/// One thing that is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
    CacheInfo,
    NarInfoHit,
    NarInfoMiss,
    NarInfoError,
    /// Not here, and cache.nixos.org has it: Nix takes it from there.
    NarInfoUpstream,
    NarHit,
    NarMiss,
    NarError,
    NotFound,
    LookupOk,
    LookupFail,
    LookupRefused,
    /// One of the [`Counter::NarHit`]s, sent from the bucket.
    NarFromBucket,
}

impl Counter {
    /// The counters in the order of their slots, with their JSON names.
    /// The lookup names are the ones `/stats.json` has always used.
    #[must_use]
    pub fn all() -> [(Counter, &'static str); 13] {
        [
            (Counter::CacheInfo, "cache_info"),
            (Counter::NarInfoHit, "narinfo_hit"),
            (Counter::NarInfoMiss, "narinfo_miss"),
            (Counter::NarInfoError, "narinfo_error"),
            (Counter::NarInfoUpstream, "narinfo_upstream"),
            (Counter::NarHit, "nar_hit"),
            (Counter::NarMiss, "nar_miss"),
            (Counter::NarError, "nar_error"),
            (Counter::NotFound, "not_found"),
            (Counter::LookupOk, "pull_ok"),
            (Counter::LookupFail, "pull_fail"),
            (Counter::LookupRefused, "pull_refused"),
            (Counter::NarFromBucket, "nar_from_bucket"),
        ]
    }

    /// Whether the chart of the last hour shows it: what Nix asked about
    /// paths, and not the health check's steady `nix-cache-info`.
    #[must_use]
    pub fn is_about_a_path(self) -> bool {
        self.is_request() && !matches!(self, Counter::CacheInfo | Counter::NotFound)
    }

    /// Whether Nix was asked to come back because the registry was silent.
    #[must_use]
    pub fn is_failure(self) -> bool {
        matches!(self, Counter::NarInfoError | Counter::NarError)
    }

    /// Lookups go to the registry, and a NAR from the bucket is counted as
    /// a NAR already; the rest are requests from Nix.
    fn is_request(self) -> bool {
        !matches!(
            self,
            Counter::LookupOk
                | Counter::LookupFail
                | Counter::LookupRefused
                | Counter::NarFromBucket
        )
    }
}

/// The running totals: what a store keeps, and what it was not told yet.
/// Without a store everything stays in the second.
#[derive(Debug, Default)]
pub struct Counters {
    kept: [AtomicU64; 13],
    slots: [AtomicU64; 13],
    since: AtomicU64,
}

impl Counters {
    #[must_use]
    pub fn new() -> Counters {
        Counters::default()
    }

    pub fn add(&self, counter: Counter) {
        self.slots[counter as usize].fetch_add(1, Ordering::Relaxed);
    }

    #[must_use]
    pub fn get(&self, counter: Counter) -> u64 {
        self.kept[counter as usize].load(Ordering::Relaxed) + self.unsaved(counter)
    }

    fn unsaved(&self, counter: Counter) -> u64 {
        self.slots[counter as usize].load(Ordering::Relaxed)
    }

    /// Every counter by name, with what the store has to add to it.
    #[must_use]
    pub fn to_save(&self) -> [(Counter, &'static str, u64); 13] {
        Counter::all().map(|(counter, name)| (counter, name, self.unsaved(counter)))
    }

    /// The store added `sent` and answered its total. A total too small for
    /// what it had before means that it lost its data: the difference is
    /// sent again next time.
    pub fn saved(&self, counter: Counter, sent: u64, total: u64) {
        let place = counter as usize;
        let before = self.kept[place].swap(total, Ordering::Relaxed);
        let lost = (before + sent).saturating_sub(total);
        self.slots[place].fetch_add(lost, Ordering::Relaxed);
        self.slots[place].fetch_sub(sent, Ordering::Relaxed);
    }

    /// Counts up to `total` where a copy of the totals has more than this:
    /// the store lost what it had. The store is told next time.
    pub fn catch_up(&self, counter: Counter, total: u64) {
        let missing = total.saturating_sub(self.get(counter));
        self.slots[counter as usize].fetch_add(missing, Ordering::Relaxed);
    }

    /// When the totals began, in seconds since 1970.
    pub fn began(&self, since: u64) {
        self.since.store(since, Ordering::Relaxed);
    }

    #[must_use]
    pub fn since(&self) -> u64 {
        self.since.load(Ordering::Relaxed)
    }

    /// `/stats.json`: the totals, the repository, the last hour and the last day.
    #[must_use]
    pub fn json(
        &self,
        uptime_secs: u64,
        remembered: usize,
        repository: &str,
        minutes: &str,
        hours: &str,
    ) -> String {
        let total: u64 = Counter::all()
            .into_iter()
            .filter(|(counter, _name)| counter.is_request())
            .map(|(counter, _name)| self.get(counter))
            .sum();
        let mut json =
            format!("{{\"uptime\":{uptime_secs},\"cached\":{remembered},\"total\":{total}");
        for (counter, name) in Counter::all() {
            json.extend([",\"", name, "\":", &self.get(counter).to_string()]);
        }
        let repository = serde_json::Value::from(repository);
        let since = self.since();
        let _ = write!(
            json,
            ",\"since\":{since},\"repository\":{repository},\"minutes\":{minutes},\"hours\":{hours}}}"
        );
        json
    }
}
