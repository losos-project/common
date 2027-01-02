use ghcr_cache_core::{ClonePart, Config, Reply};

fn parts() -> [ClonePart; 5] {
    let pairs = [("LOSOS_GHCR_CACHE".to_string(), "ghcr.io/a/b".to_string())];
    ClonePart::all(&Config::from_pairs(pairs).expect("the settings"), 0)
}

#[test]
fn a_copy_writes_back_what_was_there() {
    let [totals, hour, _day, _demand, traffic] = parts();
    assert_eq!(totals.questions().len(), 14);
    assert_eq!(traffic.questions()[0][2], "1970-01");
    let copy = hour.copy(&[Reply::Text("5 [[1,0]]".to_string())]);
    let copy = copy.expect("a copy");
    let key = "losos-ghcr-cache:ghcr.io/a/b:hour";
    assert_eq!(
        hour.commands(&copy),
        [["SET", key, "5 [[1,0]]", "EX", "604800"]]
    );
    let answers = [Reply::Text("7".to_string()), Reply::Nothing];
    let copy = totals.copy(&answers).expect("a copy");
    let expected = ["HSET", "losos-ghcr-cache:ghcr.io/a/b", "cache_info", "7"];
    assert_eq!(totals.commands(&copy), [expected]);
}

#[test]
fn a_copy_writes_nothing_else() {
    let [_totals, hour, _day, _demand, _traffic] = parts();
    assert_eq!(hour.copy(&[Reply::Nothing]), None);
    for other in [
        "",
        "[]",
        r#"[["FLUSHALL"]]"#,
        r#"[["DEL","losos-ghcr-cache:ghcr.io/a/b:hour"]]"#,
        r#"[["SET","another-program","1"]]"#,
    ] {
        let none: [Vec<String>; 0] = [];
        assert_eq!(hour.commands(other), none, "{other}");
    }
}
