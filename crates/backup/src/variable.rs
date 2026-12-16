//! The variables of the credential file: all the scripts will read.

/// One line of [`crate::Bucket::env_file`]. The module's scripts export
/// these names and no other, so the file can never set anything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variable {
    /// restic's repository, `s3:<endpoint>/<bucket>[/<prefix>]`.
    Repository,
    /// The access key id.
    AccessKeyId,
    /// The secret key.
    SecretAccessKey,
    /// The region, when the provider wants one.
    Region,
    /// The data packs' class, turned into `-o s3.storage-class=`.
    StorageClass,
    /// `1` when a restore has to ask AWS to thaw the data first.
    Thaw,
}

impl Variable {
    /// The variable's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Variable::Repository => "RESTIC_REPOSITORY",
            Variable::AccessKeyId => "AWS_ACCESS_KEY_ID",
            Variable::SecretAccessKey => "AWS_SECRET_ACCESS_KEY",
            Variable::Region => "AWS_DEFAULT_REGION",
            Variable::StorageClass => "LOSOS_S3_STORAGE_CLASS",
            Variable::Thaw => "LOSOS_S3_THAW",
        }
    }

    /// Every variable, in the order the file is written.
    #[must_use]
    pub fn all() -> [Variable; 6] {
        [
            Variable::Repository,
            Variable::AccessKeyId,
            Variable::SecretAccessKey,
            Variable::Region,
            Variable::StorageClass,
            Variable::Thaw,
        ]
    }

    /// This variable's value in a credential file's text, if set.
    #[must_use]
    pub fn read(self, env_file: &str) -> Option<String> {
        let prefix = format!("{}=", self.name());
        env_file
            .lines()
            .find_map(|l| l.strip_prefix(&prefix))
            .filter(|v| !v.is_empty())
            .map(str::to_string)
    }
}
