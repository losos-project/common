//! Where the proxy keeps what it must not forget. Each is optional.

use alloc::string::String;

use crate::{
    allowance::Allowance,
    bucket::BucketAddress,
    store::{PostgresAddress, StoreAddress},
    values::Values,
};

#[derive(Clone, Debug)]
pub struct Stores {
    totals: Option<StoreAddress>,
    copy: Option<PostgresAddress>,
    list: Option<PostgresAddress>,
    front: Option<StoreAddress>,
    bucket: Option<BucketAddress>,
    bucket_traffic: Allowance,
}

impl Stores {
    pub(crate) fn new(values: &Values) -> Stores {
        let text = |name: &str| -> String { values.text(name, "") };
        let megabytes = values.number("LOSOS_GHCR_CACHE_BUCKET_MONTH_MB", 4_000u64);
        Stores {
            totals: StoreAddress::parse(&text("LOSOS_GHCR_CACHE_STORE_URL")),
            copy: PostgresAddress::new(text("LOSOS_GHCR_CACHE_POSTGRES_URL")),
            list: PostgresAddress::new(text("LOSOS_GHCR_CACHE_LIST_URL")),
            front: StoreAddress::parse(&text("LOSOS_GHCR_CACHE_LIST_STORE_URL")),
            bucket: BucketAddress::parse(&text("LOSOS_GHCR_CACHE_BUCKET_URL")),
            bucket_traffic: Allowance::new(megabytes.saturating_mul(1_000_000)),
        }
    }

    /// Where the totals are kept while the proxy is stopped, if anywhere.
    #[must_use]
    pub fn totals(&self) -> Option<&StoreAddress> {
        self.totals.as_ref()
    }

    /// The Postgres that has a copy of the totals, if any.
    #[must_use]
    pub fn copy(&self) -> Option<&PostgresAddress> {
        self.copy.as_ref()
    }

    /// The Postgres that lists what the releases install, if any.
    #[must_use]
    pub fn list(&self) -> Option<&PostgresAddress> {
        self.list.as_ref()
    }

    /// The store that has the known paths for a few hours, if any.
    #[must_use]
    pub fn front(&self) -> Option<&StoreAddress> {
        self.front.as_ref()
    }

    /// The bucket for the NARs asked for most, if any.
    #[must_use]
    pub fn bucket(&self) -> Option<&BucketAddress> {
        self.bucket.as_ref()
    }

    /// How much may leave the bucket in a month.
    #[must_use]
    pub fn bucket_traffic(&self) -> Allowance {
        self.bucket_traffic
    }
}
