//! What is said to an S3-compatible bucket: every request is a link signed
//! for one method, one object and a few minutes. The hashing is the
//! caller's, who has a TLS library for it.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::{self, Debug, Formatter};

use crate::moment::Moment;

/// Where a bucket is, and the key that opens it:
/// `https://id:secret@host/bucket?region=eu-central-1`.
#[derive(Clone, PartialEq, Eq)]
pub struct BucketAddress {
    scheme: String,
    host: String,
    bucket: String,
    region: String,
    key: String,
    secret: String,
}

/// The key stays out of every log.
impl Debug for BucketAddress {
    fn fmt(&self, text: &mut Formatter<'_>) -> fmt::Result {
        write!(text, "BucketAddress({}/{})", self.host, self.bucket)
    }
}

impl BucketAddress {
    /// None for text that is no such address.
    #[must_use]
    pub fn parse(address: &str) -> Option<BucketAddress> {
        let (scheme, rest) = address.split_once("://")?;
        let (login, rest) = rest.split_once('@')?;
        let (key, secret) = login.split_once(':')?;
        let (host, rest) = rest.split_once('/')?;
        let (bucket, query) = rest.split_once('?').unwrap_or((rest, ""));
        let region = query.strip_prefix("region=").unwrap_or("us-east-1");
        let parts = [scheme, host, bucket, region, key, secret];
        if parts.iter().any(|part| part.is_empty()) {
            return None;
        }
        let [scheme, host, bucket, region, key, secret] = parts.map(ToString::to_string);
        Some(BucketAddress {
            scheme,
            host,
            bucket,
            region,
            key,
            secret,
        })
    }

    #[must_use]
    pub fn secret(&self) -> &str {
        &self.secret
    }
}

/// One request before it is signed.
pub struct BucketRequest<'bucket> {
    address: &'bucket BucketAddress,
    method: &'static str,
    path: String,
    query: String,
    moment: Moment,
}

impl<'bucket> BucketRequest<'bucket> {
    /// The object that has the NAR `digest` names, with or without its
    /// `sha256:`.
    #[must_use]
    pub fn nar(digest: &str) -> String {
        format!("nar/{}", digest.trim_start_matches("sha256:"))
    }

    /// Reads (`GET`) or writes (`PUT`) `object`.
    #[must_use]
    pub fn on(
        address: &'bucket BucketAddress,
        method: &'static str,
        object: &str,
        now: u64,
    ) -> Self {
        Self::new(address, method, &format!("/{object}"), "", now)
    }

    /// Lists at most `most` objects, those that come `after` one.
    #[must_use]
    pub fn list(address: &'bucket BucketAddress, after: &str, most: usize, now: u64) -> Self {
        let after = after.replace('/', "%2F");
        let mut query = format!("&list-type=2&max-keys={most}");
        if !after.is_empty() {
            query.extend(["&start-after=", &after]);
        }
        Self::new(address, "GET", "", &query, now)
    }

    fn new(
        address: &'bucket BucketAddress,
        method: &'static str,
        object: &str,
        more: &str,
        now: u64,
    ) -> Self {
        let moment = Moment::at(now);
        let (day, region, stamp) = (moment.date(), &address.region, moment.stamp());
        let credential = format!("{}%2F{day}%2F{region}%2Fs3%2Faws4_request", address.key);
        BucketRequest {
            address,
            method,
            path: format!("/{}{object}", address.bucket),
            query: format!(
                "X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential={credential}\
                 &X-Amz-Date={stamp}&X-Amz-Expires=600&X-Amz-SignedHeaders=host{more}"
            ),
            moment,
        }
    }

    /// The request as both sides write it down, to be hashed.
    #[must_use]
    pub fn canonical(&self) -> String {
        format!(
            "{}\n{}\n{}\nhost:{}\n\nhost\nUNSIGNED-PAYLOAD",
            self.method, self.path, self.query, self.address.host
        )
    }

    /// What is signed, given the hash of [`BucketRequest::canonical`].
    #[must_use]
    pub fn to_sign(&self, hash: &str) -> String {
        let (stamp, day) = (self.moment.stamp(), self.moment.date());
        let region = &self.address.region;
        format!("AWS4-HMAC-SHA256\n{stamp}\n{day}/{region}/s3/aws4_request\n{hash}")
    }

    /// What the secret is hashed with, one after the other, for the key.
    #[must_use]
    pub fn key_parts(&self) -> [String; 4] {
        let region = self.address.region.clone();
        let (service, end) = ("s3".to_string(), "aws4_request".to_string());
        [self.moment.date(), region, service, end]
    }

    #[must_use]
    pub fn link(&self, signature: &str) -> String {
        let BucketAddress { scheme, host, .. } = self.address;
        let (path, query) = (&self.path, &self.query);
        format!("{scheme}://{host}{path}?{query}&X-Amz-Signature={signature}")
    }
}

/// The objects one answer to a list names, with their sizes.
pub struct Listing;

impl Listing {
    #[must_use]
    pub fn read(xml: &str) -> Vec<(String, u64)> {
        let objects = xml.split("<Contents>").skip(1);
        objects
            .filter_map(|object| {
                let size = Self::field(object, "Size")?.parse().ok()?;
                Some((Self::field(object, "Key")?.to_string(), size))
            })
            .collect()
    }

    fn field<'xml>(object: &'xml str, name: &str) -> Option<&'xml str> {
        let (_before, rest) = object.split_once(&format!("<{name}>"))?;
        Some(rest.split_once('<')?.0)
    }
}
