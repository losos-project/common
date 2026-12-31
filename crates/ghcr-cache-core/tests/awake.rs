use ghcr_cache_core::Awake;

#[test]
fn a_busy_day_wakes_it_every_minute_for_ten_hours_and_then_hourly() {
    let mut awake = Awake::default();
    let mut asked = 0;
    let mut last = 0;
    for minute in 0..1440 {
        let now = 86_400 + minute * 60;
        if awake.may_wake(now) {
            awake.woken(now);
            asked += 1;
            last = now;
        }
    }
    // Ten hours less the five minutes it stays awake, then one an hour.
    assert_eq!(asked, 596 + 14);
    assert!(last > 86_400 + 23 * 3600);
    assert!(awake.may_wake(2 * 86_400));
}

#[test]
fn a_question_now_and_then_costs_five_minutes() {
    let mut awake = Awake::default();
    for hour in 0..24 {
        assert!(awake.may_wake(hour * 3600));
        awake.woken(hour * 3600);
    }
    assert!(awake.may_wake(23 * 3600 + 60));
}
