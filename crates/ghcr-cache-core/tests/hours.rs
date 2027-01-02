use ghcr_cache_core::{Counter, Hours};

#[test]
fn each_hour_says_what_became_of_its_lookups() {
    let mut hours = Hours::new(0);
    hours.add(10, Counter::NarInfoHit);
    hours.add(20, Counter::NarInfoHit);
    hours.add(30, Counter::NarInfoMiss);
    hours.add(40, Counter::NarInfoUpstream);
    hours.add(50, Counter::NarHit);
    hours.add(2 * 3600, Counter::NarInfoMiss);
    assert_eq!(hours.json(2 * 3600), "[[2,1,1],[0,0,0],[0,1,0]]");
}

#[test]
fn a_day_later_the_hour_is_forgotten() {
    let mut hours = Hours::new(0);
    hours.add(0, Counter::NarInfoHit);
    let saved = hours.to_save(0);
    assert!(hours.json(23 * 3600 + 3599).starts_with("[[1,0,0],"));
    assert!(!hours.json(24 * 3600).contains('1'));
    let mut same_day = Hours::new(23 * 3600);
    same_day.restore(&saved);
    assert!(same_day.json(23 * 3600).starts_with("[[1,0,0],"));
    let mut next_day = Hours::new(24 * 3600);
    next_day.restore(&saved);
    assert_eq!(next_day.json(24 * 3600), "[[0,0,0]]");
}
