//! What outlives a call: locks and the cache; and route matching.

use losos_plugin_host::wit::Error;
use losos_plugin_host::{Bound, Cache, Locks, Pattern};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn a_lock_is_held_until_its_guard_drops() {
    let locks = Arc::new(Locks::default());
    let soon = || Instant::now() + Duration::from_millis(100);
    let g = locks.acquire("state", soon()).unwrap();
    assert!(matches!(
        locks.acquire("state", soon()),
        Err(Error::TimedOut)
    ));
    // Another name is another lock.
    let other = locks.acquire("look", soon()).unwrap();
    let l2 = locks.clone();
    let waiter = std::thread::spawn(move || {
        l2.acquire("state", Instant::now() + Duration::from_secs(5))
            .is_ok()
    });
    std::thread::sleep(Duration::from_millis(50));
    drop(g);
    assert!(waiter.join().unwrap());
    drop(other);
}

#[test]
fn the_cache_expires_and_evicts_the_oldest() {
    let cap = Bound::CacheBytes.bytes();
    let mut c = Cache::default();
    c.set("a", vec![1], None);
    assert_eq!(c.get("a"), Some(vec![1]));
    c.set("t", vec![2], Some(Duration::from_millis(1)));
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(c.get("t"), None);
    let big = vec![0u8; cap / 2];
    c.set("b1", big.clone(), None);
    c.set("b2", big, None);
    assert_eq!(c.get("a"), None, "the oldest goes first");
    assert_eq!(c.get("b1"), None);
    assert!(c.get("b2").is_some());
    assert!(c.bytes() <= cap);
    c.set("huge", vec![0u8; cap + 1], None);
    assert_eq!(c.get("huge"), None);
    c.remove("b2");
    assert_eq!(c.bytes(), 0);
}

#[test]
fn routes_match_by_segment() {
    let look = Pattern("/api/look");
    assert_eq!(look.matches("/api/look"), Some(vec![]));
    assert_eq!(look.matches("/api/look/"), None);
    assert_eq!(look.matches("/api/looks"), None);
    let widget = Pattern("/api/look/widgets/{id}");
    let id = |v: &str| Some(vec![("id".to_string(), v.to_string())]);
    assert_eq!(widget.matches("/api/look/widgets/w12"), id("w12"));
    assert_eq!(widget.matches("/api/look/widgets/a%20b"), id("a b"));
    assert_eq!(widget.matches("/api/look/widgets/"), None);
    assert_eq!(widget.matches("/api/look/widgets/a/b"), None);
    assert_eq!(
        Pattern("/api/x/{id}").matches("/api/x/%ff"),
        None,
        "not UTF-8"
    );
    assert!(widget.literal_segments() > Pattern("/api/{a}/{b}/{c}").literal_segments());
}
