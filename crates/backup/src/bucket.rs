//! A checked bucket, as restic and the scripts want it.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{StorageClass, Variable};

/// Where backups go. Serialised whole only into a private file or a
/// credential; a page gets [`Bucket::public`]. Every field was checked by
/// [`crate::BucketInput::into_bucket`].
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bucket {
    /// `https://s3.example.org`, no path.
    pub endpoint: String,
    /// The bucket's name.
    pub bucket: String,
    /// A folder inside the bucket, so one bucket holds several machines.
    #[serde(default)]
    pub prefix: String,
    /// Some providers want one (AWS); most accept anything.
    #[serde(default)]
    pub region: String,
    /// The access key id.
    pub access_key_id: String,
    /// The secret key.
    pub secret_access_key: String,
    /// The data packs' class; settings saved before the choice read as
    /// Standard.
    #[serde(default)]
    pub storage_class: StorageClass,
}

impl fmt::Debug for Bucket {
    /// Hand-written so the secret can never reach a log line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bucket")
            .field("endpoint", &self.endpoint)
            .field("bucket", &self.bucket)
            .field("prefix", &self.prefix)
            .field("region", &self.region)
            .field("access_key_id", &self.access_key_id)
            .field("storage_class", &self.storage_class)
            .finish_non_exhaustive()
    }
}

impl Bucket {
    /// restic's name for the repository: `s3:<endpoint>/<bucket>[/<prefix>]`.
    #[must_use]
    pub fn repository(&self) -> String {
        if self.prefix.is_empty() {
            format!("s3:{}/{}", self.endpoint, self.bucket)
        } else {
            format!("s3:{}/{}/{}", self.endpoint, self.bucket, self.prefix)
        }
    }

    /// The credential file the scripts read, one `NAME=value` per line.
    /// No value holds a character systemd's or the shell's parser treats
    /// specially, so nothing is quoted and nothing can be quoted wrong.
    #[must_use]
    pub fn env_file(&self) -> String {
        let class = self.storage_class;
        Variable::all()
            .into_iter()
            .filter_map(|v| {
                let value = match v {
                    Variable::Repository => Some(self.repository()),
                    Variable::AccessKeyId => Some(self.access_key_id.clone()),
                    Variable::SecretAccessKey => Some(self.secret_access_key.clone()),
                    Variable::Region => Some(self.region.clone()).filter(|r| !r.is_empty()),
                    Variable::StorageClass => class.aws_name().map(str::to_string),
                    Variable::Thaw => class.needs_thaw().then(|| "1".to_string()),
                };
                value.map(|value| format!("{}={value}\n", v.name()))
            })
            .collect()
    }

    /// What a page may see: everything but the secret, and whether one is
    /// set.
    #[must_use]
    pub fn public(&self) -> serde_json::Value {
        serde_json::json!({
            "endpoint": self.endpoint,
            "bucket": self.bucket,
            "prefix": self.prefix,
            "region": self.region,
            "accessKeyId": self.access_key_id,
            "hasSecret": !self.secret_access_key.is_empty(),
            "storageClass": self.storage_class,
        })
    }

    /// Whether the endpoint is AWS's own S3, the only place the Glacier
    /// classes exist, regional, dual-stack and FIPS forms included.
    #[must_use]
    pub fn is_aws(endpoint: &str) -> bool {
        endpoint
            .strip_prefix("https://")
            .and_then(|host| host.split(['/', ':']).next())
            .is_some_and(|host| host.starts_with("s3") && host.ends_with(".amazonaws.com"))
    }
}
