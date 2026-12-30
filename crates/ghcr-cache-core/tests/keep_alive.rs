use ghcr_cache_core::KeepAlive;

fn hour(hour: u64) -> u64 {
    20_000 * 24 * 60 * 60 + hour * 60 * 60
}

/// The hours of a day in which `hours` asks.
fn asked(hours: &str) -> Vec<u64> {
    let keep_alive = KeepAlive::new("https://cache.example/stats.json", hours);
    (0..24)
        .filter(|&start| keep_alive.address(hour(start)).is_some())
        .collect()
}

#[test]
fn it_is_off_without_an_address() {
    assert_eq!(KeepAlive::new("", "0-24").address(hour(12)), None);
}

#[test]
fn it_asks_its_own_address() {
    let keep_alive = KeepAlive::new("https://cache.example/stats.json", "0-24");
    let address = keep_alive.address(hour(12));
    assert_eq!(address, Some("https://cache.example/stats.json"));
}

#[test]
fn it_asks_only_in_the_hours_given() {
    assert_eq!(asked("0-24"), (0..24).collect::<Vec<u64>>());
    assert_eq!(asked("7-19"), (7..19).collect::<Vec<u64>>());
    assert_eq!(asked("22-2"), [0, 1, 22, 23]);
}

#[test]
fn the_last_hour_ends_on_the_hour() {
    let keep_alive = KeepAlive::new("https://cache.example/", "7-19");
    assert!(keep_alive.address(hour(19) - 1).is_some());
    assert!(keep_alive.address(hour(19)).is_none());
}

#[test]
fn hours_it_cannot_read_never_ask() {
    for unreadable in ["", "7", "7-", "seven-19", "7-25", "-1-4", "7-7"] {
        assert!(asked(unreadable).is_empty(), "{unreadable}");
    }
}
