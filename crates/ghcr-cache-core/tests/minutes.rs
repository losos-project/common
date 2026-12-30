use ghcr_cache_core::Minutes;

#[test]
fn a_minute_without_requests_is_a_zero() {
    let mut minutes = Minutes::new(0);
    minutes.add(5, false);
    minutes.add(59, true);
    minutes.add(130, false);
    assert_eq!(minutes.json(185), "[[2,1],[0,0],[1,0],[0,0]]");
}

#[test]
fn only_the_last_hour_is_kept() {
    let mut minutes = Minutes::new(0);
    minutes.add(0, false);
    minutes.add(60, true);
    let hour = minutes.json(60 * 60);
    assert!(hour.starts_with("[[1,1],[0,0]"), "{hour}");
    assert_eq!(hour.matches("],[").count(), 59);
    let empty = minutes.json(60 * 60 * 24 * 365);
    assert!(!empty.contains('1'), "{empty}");
}

#[test]
fn a_saved_hour_goes_on_where_it_was() {
    let mut before = Minutes::new(6_000);
    before.add(6_000, false);
    before.add(6_061, true);
    let saved = before.to_save(6_061);
    let mut after = Minutes::new(6_190);
    after.restore(&saved);
    after.add(6_190, false);
    assert_eq!(after.json(6_190), "[[1,0],[1,1],[0,0],[1,0]]");
}

#[test]
fn what_is_over_an_hour_old_stays_away() {
    let mut before = Minutes::new(6_000);
    before.add(6_000, false);
    before.add(6_060, false);
    let saved = before.to_save(6_060);
    let mut after = Minutes::new(6_060 + 59 * 60);
    after.restore(&saved);
    assert!(after.json(6_060 + 59 * 60).starts_with("[[1,0],[0,0]"));
    for other in ["", "7", "x [[1,0]]", "7 nonsense"] {
        let mut untouched = Minutes::new(420);
        untouched.restore(other);
        assert_eq!(untouched.json(420), "[[0,0]]", "{other}");
    }
}
