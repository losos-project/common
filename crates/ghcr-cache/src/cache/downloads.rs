//! The half of the cache that is about the NARs themselves.

use std::sync::{Arc, PoisonError};

use ghcr_cache_core::Artifact;

use super::{AskAgain, Cache};
use crate::{
    links::Links,
    registry::{NarSource, Registry},
    shelf::Shelf,
};

impl Cache {
    pub(crate) fn registry(&self) -> &Registry {
        &self.registry
    }

    pub(crate) fn links(&self) -> &Links {
        &self.links
    }

    pub(crate) fn shelf(&self) -> Option<&Shelf> {
        self.shelf.as_ref()
    }

    /// The bytes of a published NAR. A link into the registry's storage is
    /// good for minutes, so the jobs of one CI run share it.
    pub(crate) async fn nar(&self, hash: &str, nar: &Artifact) -> Result<NarSource, AskAgain> {
        let redirect = self.config.redirect_nars();
        let _turn = if redirect {
            Some(self.turns.take(hash).await)
        } else {
            None
        };
        if let Some(link) = self.links.find(hash) {
            return Ok(NarSource::Storage(link));
        }
        let answer = self.registry.nar(nar.nar_digest(), redirect).await;
        let source = self.checked(hash, answer)?;
        match &source {
            NarSource::Storage(link) => self.links.remember(hash, link),
            NarSource::Stream(_) => {}
            NarSource::Gone => self.index().forget(hash),
        }
        Ok(source)
    }

    /// Notes an artifact the registry was asked for, to be listed. Without
    /// a list, or when it does not answer for long, some are not noted.
    pub(super) fn is_fresh(&self, hash: &str, found: &Arc<Artifact>) {
        let mut fresh = self.fresh.lock().unwrap_or_else(PoisonError::into_inner);
        if self.config.stores().list().is_some() && fresh.len() < 5_000 {
            fresh.push((hash.to_string(), found.clone()));
        }
    }

    /// What was noted since the last time.
    pub(crate) fn take_fresh(&self) -> Vec<(String, Arc<Artifact>)> {
        std::mem::take(&mut *self.fresh.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
