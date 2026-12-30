//! The client of the bucket: signed links, for others and for itself.

use std::{fmt::Write, io, time::Duration};

use aws_lc_rs::{digest, hmac};
use ghcr_cache_core::{BucketAddress, BucketRequest, Listing};
use reqwest::{Client, StatusCode};

use crate::clock::Clock;

pub(crate) struct Bucket {
    address: BucketAddress,
    client: Client,
}

impl Bucket {
    pub(crate) fn new(address: &BucketAddress) -> reqwest::Result<Bucket> {
        Ok(Bucket {
            address: address.clone(),
            client: Client::builder()
                .user_agent("losos-ghcr-cache")
                .timeout(Duration::from_secs(20))
                .build()?,
        })
    }

    /// The hash of `bytes` as a registry writes it, without `sha256:`.
    pub(crate) fn hash(bytes: &[u8]) -> String {
        Self::hex(digest::digest(&digest::SHA256, bytes).as_ref())
    }

    /// A link anyone may download the NAR with for ten minutes.
    pub(crate) fn link(&self, digest: &str) -> String {
        self.on("GET", &BucketRequest::nar(digest))
    }

    pub(crate) async fn put(&self, object: &str, bytes: Vec<u8>) -> reqwest::Result<()> {
        let request = self.client.put(self.on("PUT", object)).body(bytes);
        request.send().await?.error_for_status()?;
        Ok(())
    }

    /// The text of `object`, or None when there is no such object.
    pub(crate) async fn get(&self, object: &str) -> reqwest::Result<Option<String>> {
        let answer = self.client.get(self.on("GET", object)).send().await?;
        if answer.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        answer.error_for_status()?.text().await.map(Some)
    }

    /// An error without the address, which is signed.
    pub(crate) fn error(error: reqwest::Error) -> io::Error {
        io::Error::other(error.without_url())
    }

    /// The first `most` objects that come `after` one.
    pub(crate) async fn list(
        &self,
        after: &str,
        most: usize,
    ) -> reqwest::Result<Vec<(String, u64)>> {
        let request = BucketRequest::list(&self.address, after, most, Clock::now());
        let answer = self.client.get(self.sign(&request)).send().await?;
        Ok(Listing::read(&answer.error_for_status()?.text().await?))
    }

    fn on(&self, method: &'static str, object: &str) -> String {
        let request = BucketRequest::on(&self.address, method, object, Clock::now());
        self.sign(&request)
    }

    fn sign(&self, request: &BucketRequest<'_>) -> String {
        let first = format!("AWS4{}", self.address.secret()).into_bytes();
        let key = request
            .key_parts()
            .iter()
            .fold(first, |key, part| Self::keyed(&key, part).as_ref().to_vec());
        let text = request.to_sign(&Self::hash(request.canonical().as_bytes()));
        request.link(&Self::hex(Self::keyed(&key, &text).as_ref()))
    }

    fn keyed(key: &[u8], text: &str) -> hmac::Tag {
        hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), text.as_bytes())
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
    }
}
