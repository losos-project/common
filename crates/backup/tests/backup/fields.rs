//! Each field's checks, and the stored secret kept.

use losos_backup::{BucketInput, Field, Invalid};

use crate::bucket::input;

#[test]
fn leaving_the_secret_out_keeps_the_stored_one() {
    let stored = input().into_bucket(None).unwrap();
    let again = BucketInput {
        secret_access_key: None,
        ..input()
    };
    assert_eq!(again.clone().into_bucket(Some(&stored)).unwrap(), stored);
    assert_eq!(again.into_bucket(None).unwrap_err(), Invalid::SecretMissing);
    let bad_endpoint = BucketInput {
        endpoint: "ftp://x".into(),
        secret_access_key: None,
        ..input()
    };
    assert_eq!(
        bad_endpoint.into_bucket(None).unwrap_err(),
        Invalid::Endpoint
    );
}

#[test]
fn plain_http_only_inside_the_persons_network() {
    for ok in [
        "http://192.168.1.10:9000",
        "http://nas.local",
        "http://[fd00::1]:9000",
        "http://10.0.0.2",
    ] {
        let i = BucketInput {
            endpoint: ok.into(),
            ..input()
        };
        assert!(i.into_bucket(None).is_ok(), "{ok}");
    }
    for bad in [
        "http://s3.example.org",
        "http://8.8.8.8",
        "https://x/path",
        "https://u@x",
        "http://[2001:db8::1]",
    ] {
        let i = BucketInput {
            endpoint: bad.into(),
            ..input()
        };
        assert_eq!(i.into_bucket(None).unwrap_err(), Invalid::Endpoint, "{bad}");
    }
    assert!(Field::lan_host("box.home.arpa") && !Field::lan_host("[fd00::1"));
}

#[test]
fn nothing_that_could_break_the_credential_file_gets_in() {
    let cases = [
        (
            BucketInput {
                bucket: "Bad Bucket".into(),
                ..input()
            },
            Invalid::Bucket,
        ),
        (
            BucketInput {
                bucket: "ab".into(),
                ..input()
            },
            Invalid::Bucket,
        ),
        (
            BucketInput {
                prefix: "a/../b".into(),
                ..input()
            },
            Invalid::Prefix,
        ),
        (
            BucketInput {
                prefix: "a b".into(),
                ..input()
            },
            Invalid::Prefix,
        ),
        (
            BucketInput {
                region: "EU$".into(),
                ..input()
            },
            Invalid::Region,
        ),
        (
            BucketInput {
                access_key_id: "a\nb".into(),
                ..input()
            },
            Invalid::AccessKey,
        ),
        (
            BucketInput {
                access_key_id: String::new(),
                ..input()
            },
            Invalid::AccessKey,
        ),
        (
            BucketInput {
                secret_access_key: Some("x\"y".into()),
                ..input()
            },
            Invalid::Secret,
        ),
        (
            BucketInput {
                endpoint: "https://x y".into(),
                ..input()
            },
            Invalid::Endpoint,
        ),
    ];
    for (i, want) in cases {
        assert_eq!(i.into_bucket(None).unwrap_err(), want);
    }
    assert_eq!(Field::Key.max(), 128);
}
