//! Answers to requests for a NAR.

use std::{
    convert::Infallible,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use actix_web::{
    HttpResponse,
    body::{BodySize, MessageBody, SizedStream},
    http::header,
    rt,
    web::{Bytes, Data},
};
use ghcr_cache_core::{Artifact, Counter};

use crate::{
    cache::{AskAgain, Cache},
    registry::NarSource,
    server::Server,
};

/// The body a HEAD request is told the size of and never sent.
struct Withheld {
    size: u64,
}

impl MessageBody for Withheld {
    type Error = Infallible;

    fn size(&self) -> BodySize {
        BodySize::Sized(self.size)
    }

    fn poll_next(
        self: Pin<&mut Self>,
        _context: &mut Context<'_>,
    ) -> Poll<Option<Result<Bytes, Infallible>>> {
        Poll::Ready(None)
    }
}

/// One request for the NAR a narinfo named.
pub(crate) struct NarRequest<'request> {
    hash: &'request str,
    nar_name: &'request str,
    head_only: bool,
}

impl<'request> NarRequest<'request> {
    pub(crate) fn new(hash: &'request str, nar_name: &'request str, head_only: bool) -> Self {
        NarRequest {
            hash,
            nar_name,
            head_only,
        }
    }

    pub(crate) async fn answer(&self, cache: &Cache) -> HttpResponse {
        let (counter, response) = match self.found(cache).await {
            Ok(Some(response)) => (Counter::NarHit, response),
            Ok(None) => (Counter::NarMiss, Server::missing()),
            Err(AskAgain) => (Counter::NarError, Server::ask_again()),
        };
        cache.count(counter);
        response
    }

    /// Nix asks for the NAR right after its narinfo, so its link is fetched
    /// in the meantime.
    pub(crate) fn fetch_ahead(cache: &Data<Cache>, hash: &str, nar: &Arc<Artifact>) {
        if !cache.config().redirect_nars() || cache.links().find(hash).is_some() {
            return;
        }
        let (cache, hash, nar) = (cache.clone(), hash.to_string(), nar.clone());
        rt::spawn(async move {
            let _place = cache.links().ahead().acquire().await;
            let _ = cache.nar(&hash, &nar).await;
        });
    }

    /// A link is signed for a few minutes, so nobody may keep it.
    fn redirect(link: String) -> HttpResponse {
        HttpResponse::Found()
            .insert_header((header::LOCATION, link))
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .finish()
    }

    async fn found(&self, cache: &Cache) -> Result<Option<HttpResponse>, AskAgain> {
        let Some(artifact) = cache.artifact(self.hash).await? else {
            return Ok(None);
        };
        if artifact.nar_name() != self.nar_name {
            return Ok(None);
        }
        let size = artifact.nar_size();
        if self.head_only {
            return Ok(Some(
                HttpResponse::Ok()
                    .content_type("application/x-nix-nar")
                    .body(Withheld { size }),
            ));
        }
        let link = cache.links().find(self.hash);
        let from_bucket = cache
            .shelf()
            .and_then(|shelf| shelf.asked(self.hash, &artifact, link.is_none()));
        if let Some(link) = from_bucket {
            cache.count(Counter::NarFromBucket);
            return Ok(Some(Self::redirect(link)));
        }
        Ok(match cache.nar(self.hash, &artifact).await? {
            NarSource::Storage(link) => Some(Self::redirect(link)),
            NarSource::Stream(answer) => Some(
                HttpResponse::Ok()
                    .content_type("application/x-nix-nar")
                    .body(SizedStream::new(size, answer.bytes_stream())),
            ),
            NarSource::Gone => None,
        })
    }
}
