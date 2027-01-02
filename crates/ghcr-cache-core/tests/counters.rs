use ghcr_cache_core::{Counter, Counters};

#[test]
fn totals_count_requests_and_not_registry_lookups() {
    let counters = Counters::new();
    counters.add(Counter::NarInfoHit);
    counters.add(Counter::NarInfoHit);
    counters.add(Counter::NarInfoMiss);
    counters.add(Counter::LookupOk);
    counters.add(Counter::LookupRefused);
    let json = counters.json(7, 2, "ghcr.io/a\"b", "[[3,0]]", "[[2,1,0]]");
    assert!(
        json.starts_with(r#"{"uptime":7,"cached":2,"total":3,"#),
        "{json}"
    );
    for part in [
        r#""narinfo_hit":2"#,
        r#""narinfo_miss":1"#,
        r#""pull_ok":1"#,
        r#""pull_refused":1,"nar_from_bucket":0,"since":0,"repository":"ghcr.io/a\"b","minutes":[[3,0]],"hours":[[2,1,0]]}"#,
    ] {
        assert!(json.contains(part), "{part} in {json}");
    }
}

#[test]
fn the_chart_counts_what_nix_asked_about_paths() {
    assert!(Counter::NarInfoError.is_about_a_path() && Counter::NarInfoError.is_failure());
    assert!(Counter::NarHit.is_about_a_path() && !Counter::NarHit.is_failure());
    assert!(!Counter::CacheInfo.is_about_a_path() && !Counter::LookupOk.is_about_a_path());
}

/// Counts `times` hits, and saves them in a store that then has `total`.
fn save(counters: &Counters, times: u64, total: u64) {
    for _time in 0..times {
        counters.add(Counter::NarInfoHit);
    }
    counters.saved(Counter::NarInfoHit, times, total);
}

#[test]
fn a_new_proxy_goes_on_from_the_stores_total() {
    let counters = Counters::new();
    save(&counters, 0, 40);
    assert_eq!(counters.get(Counter::NarInfoHit), 40);
    save(&counters, 2, 45);
    assert_eq!(counters.get(Counter::NarInfoHit), 45);
}

#[test]
fn a_store_that_lost_its_data_gets_it_back() {
    let counters = Counters::new();
    save(&counters, 0, 40);
    save(&counters, 2, 2);
    assert_eq!(counters.get(Counter::NarInfoHit), 42);
    let missing = counters.to_save();
    assert!(missing.contains(&(Counter::NarInfoHit, "narinfo_hit", 40)));
}

#[test]
fn what_is_counted_while_saving_is_kept() {
    let counters = Counters::new();
    counters.add(Counter::NarInfoHit);
    counters.add(Counter::NarInfoHit);
    counters.saved(Counter::NarInfoHit, 1, 1);
    assert_eq!(counters.get(Counter::NarInfoHit), 2);
}

#[test]
fn a_copy_with_more_is_caught_up_with() {
    let counters = Counters::new();
    save(&counters, 0, 3);
    counters.catch_up(Counter::NarInfoHit, 40);
    counters.catch_up(Counter::NarInfoHit, 10);
    assert_eq!(counters.get(Counter::NarInfoHit), 40);
    let missing = counters.to_save();
    assert!(missing.contains(&(Counter::NarInfoHit, "narinfo_hit", 37)));
}
