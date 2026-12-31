//! The known paths in a store: the next proxy asks no registry for them.

use super::stub::{Proxy, Stub, StubStore};

#[actix_web::test]
async fn the_next_proxy_finds_the_paths_in_the_store() {
    let store = StubStore::start();
    let first = Proxy::with_front(&Stub::start_registry(), &store);
    assert!(!first.restore().await);
    first.get(&Stub::narinfo_path()).await;
    first.save_paths(true).await.expect("a store");

    // This one has no registry to ask.
    let second = Proxy::with_front("http://127.0.0.1:1", &store);
    assert!(second.restore().await);
    let answer = second.get(&Stub::narinfo_path()).await;
    assert_eq!(answer.status(), 200);
    let narinfo = answer.text().await.expect("a narinfo");
    assert!(narinfo.contains(&Stub::hash()), "{narinfo}");
}

#[actix_web::test]
async fn paths_that_expired_are_not_put_back_for_good() {
    let proxy = Proxy::with_front(&Stub::start_registry(), &StubStore::start());
    proxy.get(&Stub::narinfo_path()).await;
    proxy.save_paths(false).await.expect("a store");
    assert!(!proxy.restore().await);
}

#[actix_web::test]
async fn a_store_that_does_not_answer_is_empty() {
    let proxy = Proxy::with_front(&Stub::start_registry(), "redis://127.0.0.1:1");
    assert!(!proxy.restore().await);
    assert!(proxy.save_paths(true).await.is_err());
    assert_eq!(proxy.get(&Stub::narinfo_path()).await.status(), 200);
}
