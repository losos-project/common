use ghcr_cache_core::{Allowance, Moment};

#[test]
fn a_moment_is_written_as_the_calendar_has_it() {
    let moment = Moment::at(1_798_668_300);
    assert_eq!(moment.stamp(), "20261230T220500Z");
    assert_eq!(
        (moment.month().as_str(), moment.day_of_month()),
        ("2026-12", 30)
    );
    for (seconds, date) in [
        (0, "19700101"),
        (951_782_400, "20000229"),
        (4_107_542_400, "21000301"),
        (1_798_761_600, "20270101"),
    ] {
        assert_eq!(Moment::at(seconds).date(), date);
    }
}

#[test]
fn the_end_of_a_link_is_read() {
    let link = "https://storage.example/x?se=2026-12-30T22%3A05%3A00Z&sig=ab%3D";
    assert_eq!(Moment::end_of_link(link), Some(1_798_668_300));
    for day in 0..60_000 {
        let seconds = day * 86_400 + 3_661;
        let date = Moment::at(seconds).date();
        let text = format!("{}-{}-{}T01:01:01Z", &date[..4], &date[4..6], &date[6..]);
        assert_eq!(Moment::parse(&text), Some(seconds), "{text}");
    }
}

#[test]
fn other_links_have_no_known_end() {
    for other in [
        "https://storage.example/x",
        "https://storage.example/x?se=soon",
        "https://storage.example/x?use=2026-12-30T22:05:00Z",
        "https://storage.example/x?se=2026-13-30T22:05:00Z",
    ] {
        assert_eq!(Moment::end_of_link(other), None, "{other}");
    }
}

#[test]
fn a_month_is_spent_day_by_day() {
    let allowance = Allowance::new(3_100);
    let (first, tenth) = (1_798_761_600, 1_798_761_600 + 9 * 86_400);
    assert!(allowance.covers(60, 40, first));
    assert!(!allowance.covers(61, 40, first));
    assert!(allowance.covers(900, 100, tenth));
}
