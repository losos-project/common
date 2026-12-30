//! The NARs asked for most, in a stub bucket.

use crate::stub::{Proxy, Stub, StubBucket, StubStore};
use reqwest::Client;

/// Where the proxy sends a download of the one NAR.
async fn download(proxy: &Proxy) -> String {
    let answer = proxy.get(&Stub::nar_path()).await;
    assert_eq!(answer.status(), 302);
    let link = answer.headers()["location"].to_str().expect("a link");
    link.to_string()
}

/// A proxy that has just started, on a bucket that an earlier one filled.
async fn started(registry: &str, store: &str, bucket: &str) -> Proxy {
    let earlier = Proxy::with_bucket(registry, "1", store, bucket);
    earlier.stocker().step(true, true).await;
    for _time in 0..2 {
        assert!(download(&earlier).await.contains("/storage/nar"));
    }
    earlier.stocker().step(false, true).await;
    earlier.stocker().leave().await;
    let proxy = Proxy::with_bucket(registry, "1", store, bucket);
    proxy.stocker().restore().await;
    proxy.stocker().step(true, true).await;
    proxy
}

#[actix_web::test]
async fn a_nar_asked_for_twice_comes_from_the_bucket_until_a_link_is_at_hand() {
    let (registry, store) = (Stub::start_registry(), StubStore::start());
    let proxy = started(&registry, &store, &StubBucket::start()).await;
    let object = format!("/nars/nar/{}?", &Stub::nar_digest()[7..]);
    let link = download(&proxy).await;
    assert!(link.contains(&object), "{link}");
    let totals = proxy.stats().await;
    assert!(totals.contains(r#""nar_hit":1"#), "{totals}");
    assert!(totals.contains(r#""nar_from_bucket":1"#), "{totals}");

    proxy.get(&Stub::narinfo_path()).await;
    proxy.stats_with(r#""pull_ok":2"#).await;
    assert!(download(&proxy).await.contains("/storage/nar"));
}

#[actix_web::test]
async fn a_bucket_that_refuses_sends_nothing() {
    let (registry, store) = (Stub::start_registry(), StubStore::start());
    let bucket = StubBucket::start();
    let proxy = started(&registry, &store, &bucket).await;
    assert!(download(&proxy).await.contains("/nars/"));
    let host = bucket.split(['@', '/']).nth(3).expect("a host");
    let close = Client::new().get(format!("http://{host}/closed")).send();
    close.await.expect("the bucket closes");
    proxy.stocker().step(false, false).await;
    assert!(download(&proxy).await.contains("/storage/nar"));
}

#[actix_web::test]
async fn a_proxy_that_cannot_remember_the_traffic_uses_no_bucket() {
    let bucket = StubBucket::start();
    let proxy = Proxy::with_bucket(&Stub::start_registry(), "1", "", &bucket);
    for _time in 0..3 {
        proxy.stocker().step(true, true).await;
        assert!(download(&proxy).await.contains("/storage/nar"));
    }
}

#[actix_web::test]
async fn the_link_is_fetched_while_nix_reads_the_narinfo() {
    let proxy = Proxy::over_stub("1");
    proxy.get(&Stub::narinfo_path()).await;
    // One for the artifact and one for the link nobody asked for yet.
    proxy.stats_with(r#""pull_ok":2"#).await;
    download(&proxy).await;
    let totals = proxy.stats().await;
    assert!(totals.contains(r#""pull_ok":2"#), "{totals}");
}

#[actix_web::test]
async fn a_store_that_lost_everything_is_filled_from_its_copy() {
    let (registry, store) = (Stub::start_registry(), StubStore::start());
    let bucket = StubBucket::start();
    let first = Proxy::with_bucket(&registry, "1", &store, &bucket);
    first.save().await;
    for _time in 0..2 {
        download(&first).await;
    }
    first.save().await;
    first.stocker().step(true, true).await;
    first.cloner().copy().await;

    let emptied = StubStore::start();
    let second = Proxy::with_bucket(&registry, "1", &emptied, &bucket);
    second.cloner().restore().await;
    second.save().await;
    second.stocker().restore().await;
    second.stocker().step(true, true).await;
    assert!(download(&second).await.contains("/nars/"));
    let totals = second.stats().await;
    assert!(totals.contains(r#""nar_hit":3"#), "{totals}");

    // A store that has its totals is not written over.
    first.cloner().restore().await;
    first.save().await;
    assert!(first.stats().await.contains(r#""nar_hit":2"#));
}
