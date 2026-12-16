//! Settings in, a bucket and its credential file out.

use losos_backup::{Bucket, BucketInput, Invalid, StorageClass, Variable};

pub(crate) fn input() -> BucketInput {
    BucketInput {
        endpoint: "https://s3.eu-central-1.amazonaws.com/".into(),
        bucket: "losos-backups".into(),
        prefix: "/kitchen-box/".into(),
        region: "eu-central-1".into(),
        access_key_id: "AKIAIOSFODNN7EXAMPLE".into(),
        secret_access_key: Some("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into()),
        storage_class: StorageClass::Standard,
    }
}

#[test]
fn settings_are_trimmed_and_named_for_restic() {
    let b = input().into_bucket(None).unwrap();
    assert_eq!(b.endpoint, "https://s3.eu-central-1.amazonaws.com");
    assert_eq!(b.prefix, "kitchen-box");
    assert_eq!(
        b.repository(),
        "s3:https://s3.eu-central-1.amazonaws.com/losos-backups/kitchen-box"
    );
    let no_prefix = BucketInput {
        prefix: String::new(),
        ..input()
    }
    .into_bucket(None)
    .unwrap();
    assert_eq!(
        no_prefix.repository(),
        "s3:https://s3.eu-central-1.amazonaws.com/losos-backups"
    );
}

#[test]
fn standard_sends_no_class_and_no_thaw() {
    let env = input().into_bucket(None).unwrap().env_file();
    assert_eq!(
        env,
        "RESTIC_REPOSITORY=s3:https://s3.eu-central-1.amazonaws.com/losos-backups/kitchen-box\n\
         AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE\n\
         AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY\n\
         AWS_DEFAULT_REGION=eu-central-1\n"
    );
    assert_eq!(
        Variable::SecretAccessKey.read(&env).as_deref(),
        Some("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY")
    );
    assert_eq!(Variable::Thaw.read(&env), None);
}

#[test]
fn a_glacier_class_reaches_restic_and_a_thaw_is_asked_for() {
    let b = BucketInput {
        storage_class: StorageClass::DeepArchive,
        ..input()
    }
    .into_bucket(None)
    .unwrap();
    let env = b.env_file();
    assert_eq!(
        Variable::StorageClass.read(&env).as_deref(),
        Some("DEEP_ARCHIVE")
    );
    assert_eq!(Variable::Thaw.read(&env).as_deref(), Some("1"));
    assert_eq!(b.public()["storageClass"], "deepArchive");
    let instant = BucketInput {
        storage_class: StorageClass::GlacierInstant,
        ..input()
    };
    assert_eq!(
        Variable::Thaw.read(&instant.into_bucket(None).unwrap().env_file()),
        None
    );
}

#[test]
fn glacier_only_on_aws() {
    let other = BucketInput {
        endpoint: "https://s3.example.org".into(),
        storage_class: StorageClass::Glacier,
        ..input()
    };
    assert_eq!(other.into_bucket(None).unwrap_err(), Invalid::ClassNotOnAws);
    assert!(Bucket::is_aws("https://s3.amazonaws.com"));
    assert!(Bucket::is_aws(
        "https://s3.dualstack.us-east-1.amazonaws.com"
    ));
    assert!(!Bucket::is_aws("https://s3.amazonaws.com.evil.example"));
    assert!(!Bucket::is_aws("http://s3.amazonaws.com"));
}

#[test]
fn the_secret_never_reaches_a_page_or_a_log() {
    let b = input().into_bucket(None).unwrap();
    assert!(!format!("{b:?}").contains("wJalr"));
    assert!(!b.public().to_string().contains("wJalr"));
    assert_eq!(b.public()["hasSecret"], true);
}

#[test]
fn a_bucket_saved_before_the_class_reads_as_standard() {
    let old = r#"{"endpoint":"https://s3.example.org","bucket":"b-1","accessKeyId":"k","secretAccessKey":"s"}"#;
    let b: Bucket = serde_json::from_str(old).unwrap();
    assert_eq!(b.storage_class, StorageClass::Standard);
    assert_eq!(b.prefix, "");
}
