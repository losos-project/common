//! Lists a release: asks the registry about each of its paths and writes
//! the answers where the proxy reads them.

use std::{io, sync::Arc};

use actix_web::rt;
use ghcr_cache_core::{Artifact, Closure, Config};
use tokio::sync::Semaphore;

use crate::{
    registry::{Registry, Unavailable},
    release_list::ReleaseList,
};

/// The registry to ask and the list to write.
pub struct Publisher {
    registry: Arc<Registry>,
    lookups: Arc<Semaphore>,
    list: ReleaseList,
}

impl Publisher {
    /// # Errors
    /// Returns an error when no list is set or it cannot be reached.
    pub fn new(config: &Config) -> io::Result<Publisher> {
        let list = ReleaseList::new(config)?
            .ok_or_else(|| io::Error::other("LOSOS_GHCR_CACHE_LIST_URL names no Postgres"))?;
        Ok(Publisher {
            registry: Arc::new(Registry::new(config).map_err(io::Error::other)?),
            lookups: Arc::new(Semaphore::new(config.max_lookups())),
            list,
        })
    }

    /// Lists `release`, and says how many of its paths the registry holds.
    ///
    /// # Errors
    /// Returns an error, with nothing written, when the registry stays
    /// silent about a path or the list cannot be written.
    pub async fn publish(&self, release: &str, closure: &Closure) -> io::Result<usize> {
        let hashes = closure
            .paths()
            .filter_map(|(path, _info)| Closure::hash(path));
        let asked: Vec<_> = hashes
            .map(|hash| {
                let (registry, lookups) = (self.registry.clone(), self.lookups.clone());
                rt::spawn(Self::ask(registry, lookups, hash.to_string()))
            })
            .collect();
        let mut published = Vec::with_capacity(asked.len());
        for answer in asked {
            published.push(answer.await.map_err(io::Error::other)??);
        }
        let written = self.list.write(release, closure, &published).await;
        written.map_err(io::Error::other)?;
        Ok(published.iter().flatten().count())
    }

    /// Asks up to three times: one lost answer among thousands is common.
    async fn ask(
        registry: Arc<Registry>,
        lookups: Arc<Semaphore>,
        hash: String,
    ) -> io::Result<Option<Artifact>> {
        let _slot = lookups.acquire().await.map_err(io::Error::other)?;
        let mut answer = registry.artifact(&hash).await;
        for _again in 0..2 {
            if answer.is_err() {
                answer = registry.artifact(&hash).await;
            }
        }
        answer.map_err(|error: Unavailable| io::Error::other(format!("{hash}: {}", error.reason())))
    }
}
