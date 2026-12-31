//! The real proxy on a stub registry, and a client to ask it.

use std::{io, net::TcpListener, thread, time::Duration};

use actix_web::{rt, web::Data};
use ghcr_cache_core::Config;
use losos_ghcr_cache::{Cache, Cloner, Front, Keeper, Server, Stocker};
use reqwest::{Client, Response, redirect::Policy};

use super::{Stub, built_page::BuiltPage};

/// A running proxy and a client that follows no redirect.
pub(crate) struct Proxy {
    address: String,
    client: Client,
    keeper: Keeper,
    stocker: Stocker,
    cloner: Cloner,
    cache: Data<Cache>,
    front: Option<Front>,
}

impl Proxy {
    pub(crate) fn over_stub(redirect: &str) -> Proxy {
        Proxy::over(&Stub::start_registry(), redirect)
    }

    pub(crate) fn over(registry: &str, redirect: &str) -> Proxy {
        Proxy::with_store(registry, redirect, "")
    }

    pub(crate) fn with_store(registry: &str, redirect: &str, store: &str) -> Proxy {
        Proxy::with_bucket(registry, redirect, store, "")
    }

    /// A proxy that keeps its totals in the store at `store`, and the NARs
    /// asked for most in `bucket`.
    pub(crate) fn with_bucket(registry: &str, redirect: &str, store: &str, bucket: &str) -> Proxy {
        Proxy::with(
            registry,
            [
                ("LOSOS_GHCR_CACHE_REDIRECT", redirect),
                ("LOSOS_GHCR_CACHE_STORE_URL", store),
                ("LOSOS_GHCR_CACHE_BUCKET_URL", bucket),
                ("LOSOS_GHCR_CACHE_BUCKET_MONTH_MB", "31"),
            ],
        )
    }

    /// A proxy that has the paths it knows in the store at `store`.
    pub(crate) fn with_front(registry: &str, store: &str) -> Proxy {
        Proxy::with(registry, [("LOSOS_GHCR_CACHE_LIST_STORE_URL", store)])
    }

    fn with<const COUNT: usize>(registry: &str, more: [(&str, &str); COUNT]) -> Proxy {
        let config = Config::from_pairs(
            [
                ("LOSOS_GHCR_CACHE", "ghcr.io/example/system/nix-cache"),
                ("LOSOS_GHCR_CACHE_REGISTRY_URL", registry),
                ("LOSOS_GHCR_CACHE_UPSTREAM_URL", registry),
                ("LOSOS_GHCR_CACHE_REGISTRY_TIMEOUT", "1"),
            ]
            .into_iter()
            .chain(more)
            .map(|(name, value)| (name.to_string(), value.to_string())),
        )
        .expect("the settings");
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the proxy");
        let address = listener.local_addr().expect("the proxy's address");
        let front = Front::new(&config);
        let page = Data::new(BuiltPage::read(address.port()));
        let cache = Data::new(Cache::new(config).expect("a cache"));
        let keeper = Keeper::new(cache.clone()).expect("a keeper");
        let cloner = Cloner::new(cache.clone());
        let stocker = Stocker::new(cache.clone());
        let served = cache.clone();
        thread::spawn(move || {
            rt::System::new().block_on(async {
                Server::run(listener, served, page)
                    .expect("run the proxy")
                    .await
            })
        });
        let client = Client::builder()
            .redirect(Policy::none())
            .no_proxy()
            .build()
            .expect("a client");
        Proxy {
            address: format!("http://{address}"),
            client,
            keeper,
            stocker,
            cloner,
            cache,
            front,
        }
    }

    pub(crate) fn address(&self) -> &str {
        &self.address
    }

    pub(crate) async fn save(&self) {
        self.keeper.save().await;
    }

    /// Whether the store in front had paths.
    pub(crate) async fn restore(&self) -> bool {
        self.front().restore(&self.cache).await
    }

    pub(crate) async fn save_paths(&self, read: bool) -> io::Result<()> {
        self.front().save(&self.cache, read).await
    }

    fn front(&self) -> &Front {
        self.front.as_ref().expect("a store in front")
    }

    pub(crate) fn cloner(&self) -> &Cloner {
        &self.cloner
    }

    pub(crate) fn stocker(&self) -> &Stocker {
        &self.stocker
    }

    pub(crate) async fn get(&self, path: &str) -> Response {
        let request = self.client.get(format!("{}{path}", self.address));
        request.send().await.expect("an answer")
    }

    pub(crate) async fn head(&self, path: &str) -> Response {
        let request = self.client.head(format!("{}{path}", self.address));
        request.send().await.expect("an answer")
    }

    pub(crate) async fn stats(&self) -> String {
        let answer = self.get("/stats.json").await;
        answer.text().await.expect("the totals")
    }

    /// The totals once they hold `part`: a path that is not published is
    /// counted after its answer.
    pub(crate) async fn stats_with(&self, part: &str) -> String {
        for _wait in 0..100 {
            let totals = self.stats().await;
            if totals.contains(part) {
                return totals;
            }
            rt::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("{part} never came: {}", self.stats().await);
    }
}
