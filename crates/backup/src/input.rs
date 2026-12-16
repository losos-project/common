//! What a person sends to set the bucket.

use serde::Deserialize;

use crate::{Bucket, Field, Invalid, StorageClass};

/// The settings as typed. The secret may be left out to keep the stored
/// one, so a form never has to show it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BucketInput {
    /// The endpoint; a trailing slash is dropped.
    pub endpoint: String,
    /// The bucket's name.
    pub bucket: String,
    /// The folder; slashes around it are dropped.
    #[serde(default)]
    pub prefix: String,
    /// The region.
    #[serde(default)]
    pub region: String,
    /// The access key id.
    pub access_key_id: String,
    /// The secret, or `None` to keep the stored one.
    #[serde(default)]
    pub secret_access_key: Option<String>,
    /// The data packs' class.
    #[serde(default)]
    pub storage_class: StorageClass,
}

impl BucketInput {
    /// Check every field, trimmed, and take the stored secret when none
    /// was sent.
    ///
    /// # Errors
    /// The first [`Invalid`] field.
    pub fn into_bucket(self, stored: Option<&Bucket>) -> Result<Bucket, Invalid> {
        let endpoint = self.endpoint.trim().trim_end_matches('/').to_string();
        let bucket = self.bucket.trim().to_string();
        let prefix = self.prefix.trim().trim_matches('/').to_string();
        let region = self.region.trim().to_string();
        let access_key_id = self.access_key_id.trim().to_string();
        let checks = [
            (Field::Endpoint, &endpoint, Invalid::Endpoint),
            (Field::Bucket, &bucket, Invalid::Bucket),
            (Field::Prefix, &prefix, Invalid::Prefix),
            (Field::Region, &region, Invalid::Region),
            (Field::Key, &access_key_id, Invalid::AccessKey),
        ];
        if let Some((.., invalid)) = checks.into_iter().find(|(f, v, _)| !f.accepts(v)) {
            return Err(invalid);
        }
        let secret_access_key = match self.secret_access_key.map(|s| s.trim().to_string()) {
            Some(s) if !s.is_empty() => s,
            _ => stored
                .map(|b| b.secret_access_key.clone())
                .ok_or(Invalid::SecretMissing)?,
        };
        if !Field::Key.accepts(&secret_access_key) {
            return Err(Invalid::Secret);
        }
        if self.storage_class != StorageClass::Standard && !Bucket::is_aws(&endpoint) {
            return Err(Invalid::ClassNotOnAws);
        }
        Ok(Bucket {
            endpoint,
            bucket,
            prefix,
            region,
            access_key_id,
            secret_access_key,
            storage_class: self.storage_class,
        })
    }
}
