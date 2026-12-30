//! Settings, parsed once from name/value pairs the caller supplies.

use alloc::{format, string::String};
use core::{
    error::Error,
    fmt::{self, Display, Formatter},
};

use crate::{
    keep_alive::KeepAlive,
    registry::Repository,
    store::{PostgresAddress, StoreAddress},
    values::Values,
};

/// `LOSOS_GHCR_CACHE` is not set: there is no repository to serve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoRepository;

impl Display for NoRepository {
    fn fmt(&self, text: &mut Formatter<'_>) -> fmt::Result {
        text.write_str("LOSOS_GHCR_CACHE names no repository, such as ghcr.io/owner/name/nix-cache")
    }
}

impl Error for NoRepository {}

/// Every setting the proxy runs on. Environment access stays with the
/// caller: this parses pairs, so the rules test without a process.
#[derive(Clone, Debug)]
pub struct Config {
    host: String,
    port: u16,
    server_version: String,
    repository: String,
    registry_url: String,
    registry_timeout_secs: u64,
    max_lookups: usize,
    absent_secs: u64,
    redirect_nars: bool,
    store_dir: String,
    priority: String,
    want_mass_query: String,
    page_dir: String,
    upstream_url: String,
    keep_alive: KeepAlive,
    store: Option<StoreAddress>,
    copy: Option<PostgresAddress>,
    list: Option<PostgresAddress>,
}

impl Config {
    /// Parses pairs with the proxy's defaults. The priority is above the 40
    /// of cache.nixos.org, which Nix then asks first.
    ///
    /// # Errors
    /// Returns an error when no repository is named.
    pub fn from_pairs(
        pairs: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, NoRepository> {
        let values = Values::new(pairs);
        let repository = values.text("LOSOS_GHCR_CACHE", "");
        if repository.is_empty() {
            return Err(NoRepository);
        }
        Ok(Config {
            host: values.text("LOSOS_GHCR_CACHE_HOST", "127.0.0.1"),
            port: values.number("LOSOS_GHCR_CACHE_PORT", 8787),
            server_version: values.text("LOSOS_GHCR_CACHE_SERVER_VERSION", "LosOS-GHCR-Cache/2"),
            repository,
            registry_url: values.text("LOSOS_GHCR_CACHE_REGISTRY_URL", ""),
            registry_timeout_secs: values
                .number("LOSOS_GHCR_CACHE_REGISTRY_TIMEOUT", 10u64)
                .max(1),
            max_lookups: values
                .number("LOSOS_GHCR_CACHE_MAX_LOOKUPS", 32usize)
                .max(1),
            absent_secs: values.number("LOSOS_GHCR_CACHE_ABSENT_SECONDS", 300),
            redirect_nars: values.number("LOSOS_GHCR_CACHE_REDIRECT", 0u8) == 1,
            store_dir: values.text("LOSOS_GHCR_CACHE_STORE_DIR", "/nix/store"),
            priority: values.text("LOSOS_GHCR_CACHE_PRIORITY", "45"),
            want_mass_query: values.text("LOSOS_GHCR_CACHE_WANT_MASS_QUERY", "1"),
            page_dir: values.text("LOSOS_GHCR_CACHE_PAGE", ""),
            upstream_url: values.text("LOSOS_GHCR_CACHE_UPSTREAM_URL", "https://cache.nixos.org"),
            keep_alive: KeepAlive::new(
                &values.text("LOSOS_GHCR_CACHE_KEEPALIVE_URL", ""),
                &values.text("LOSOS_GHCR_CACHE_KEEPALIVE_HOURS", "0-24"),
            ),
            store: StoreAddress::parse(&values.text("LOSOS_GHCR_CACHE_STORE_URL", "")),
            copy: PostgresAddress::new(values.text("LOSOS_GHCR_CACHE_POSTGRES_URL", "")),
            list: PostgresAddress::new(values.text("LOSOS_GHCR_CACHE_LIST_URL", "")),
        })
    }

    /// The `nix-cache-info` body: store dir, mass query and priority.
    #[must_use]
    pub fn cache_info_body(&self) -> String {
        format!(
            "StoreDir: {}\nWantMassQuery: {}\nPriority: {}\n",
            self.store_dir, self.want_mass_query, self.priority
        )
    }

    /// Where the registry keeps this cache.
    #[must_use]
    pub fn registry(&self) -> Repository {
        Repository::new(&self.repository, &self.registry_url)
    }

    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    #[must_use]
    pub fn server_version(&self) -> &str {
        &self.server_version
    }

    #[must_use]
    pub fn repository(&self) -> &str {
        &self.repository
    }

    /// The folder of the built stats page, when this proxy serves it.
    #[must_use]
    pub fn page_dir(&self) -> Option<&str> {
        Some(self.page_dir.as_str()).filter(|folder| !folder.is_empty())
    }

    /// Where the public cache would describe the path of `hash`.
    #[must_use]
    pub fn upstream_narinfo(&self, hash: &str) -> String {
        format!("{}/{hash}.narinfo", self.upstream_url.trim_end_matches('/'))
    }

    #[must_use]
    pub fn keep_alive(&self) -> &KeepAlive {
        &self.keep_alive
    }

    /// Where the totals are kept while the proxy is stopped, if anywhere.
    #[must_use]
    pub fn store(&self) -> Option<&StoreAddress> {
        self.store.as_ref()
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

    /// Seconds one registry request may wait to connect or for bytes.
    #[must_use]
    pub fn registry_timeout_secs(&self) -> u64 {
        self.registry_timeout_secs
    }

    /// Registry lookups running at once.
    #[must_use]
    pub fn max_lookups(&self) -> usize {
        self.max_lookups
    }

    /// Seconds a path the registry lacks is answered from memory. Short,
    /// because CI may publish it at any moment.
    #[must_use]
    pub fn absent_secs(&self) -> u64 {
        self.absent_secs
    }

    /// Whether NARs are answered with a redirect to the registry's storage
    /// instead of passing through this process.
    #[must_use]
    pub fn redirect_nars(&self) -> bool {
        self.redirect_nars
    }
}
