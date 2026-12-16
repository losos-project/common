//! Manifests: expansion, the rules, and what cannot be granted.

use losos_plugin_host::{Bound, Expand, Limits, LoadResult, Manifest, Rules};

fn env(var: &str) -> Option<String> {
    match var {
        "LOSOS_STATE_DIR" => Some("/tmp/state".to_string()),
        "EMPTY" => Some(String::new()),
        _ => None,
    }
}

fn parse(json: &str) -> LoadResult<Manifest> {
    Manifest::parse(json.as_bytes(), "look", &env)
}

#[test]
fn a_manifest_is_expanded_and_checked() {
    let m = parse(
        r#"{
            "name": "look",
            "routes": [
                {"method": "get", "path": "/api/look"},
                {"method": "PUT", "path": "/api/look/background", "maxBody": 9000000},
                {"method": "GET", "path": "/api/look/background", "unguarded": true},
                {"method": "DELETE", "path": "/api/look/widgets/{id}"}
            ],
            "files": [
                {"path": "${LOSOS_STATE_DIR:-/var/lib/losos}/look.json", "access": "rw"},
                {"path": "${UNSET:-}", "access": "ro"}
            ],
            "exec": ["git", {"program": "/run/current-system/sw/bin/occ", "uids": [1000]}],
            "units": {"prefix": "losos-backup-", "programs": ["${EMPTY:-}", "/nix/store/x-backup/bin/backup"]},
            "http": ["http://127.0.0.1:11434", "unix:/run/losos-search/cloud.sock", "${UNSET:-}"],
            "locks": ["look"],
            "timers": [{"name": "start"}, {"name": "sync", "every": 30}],
            "config": {"lookFile": "${LOSOS_STATE_DIR}/look.json"}
        }"#,
    )
    .unwrap();
    assert_eq!(m.routes[0].method, "GET");
    assert_eq!(m.routes[0].max_body, Bound::DefaultMaxBody.bytes());
    assert_eq!(m.routes[1].max_body, 9_000_000);
    assert!(m.routes[2].unguarded);
    assert_eq!(
        m.files.len(),
        1,
        "an entry that expands to nothing is dropped"
    );
    assert_eq!(m.files[0].path, "/tmp/state/look.json");
    assert_eq!(m.exec[1].uids, [1000]);
    assert_eq!(
        m.units.as_ref().unwrap().programs,
        ["/nix/store/x-backup/bin/backup"]
    );
    assert_eq!(m.http.len(), 2);
    assert_eq!(m.config["lookFile"], "/tmp/state/look.json");
    assert_eq!(m.limits, Limits::default());
}

#[test]
fn what_cannot_be_granted_refuses_the_plugin() {
    for bad in [
        r#"{"name": "other"}"#,
        r#"{"name": "look", "filez": []}"#,
        r#"{"name": "look", "routes": [{"method": "GET", "path": "/etc/passwd"}]}"#,
        r#"{"name": "look", "routes": [{"method": "GET", "path": "/api/../x"}]}"#,
        r#"{"name": "look", "routes": [{"method": "GET", "path": "/api//x"}]}"#,
        r#"{"name": "look", "routes": [{"method": "GET", "path": "/api/x//"}]}"#,
        r#"{"name": "look", "routes": [{"method": "POST", "path": "/api/x", "unguarded": true}]}"#,
        r#"{"name": "look", "routes": [{"method": "GET", "path": "/api/x"}, {"method": "GET", "path": "/api/x"}]}"#,
        r#"{"name": "look", "routes": [{"method": "GET", "path": "/api/x", "maxBody": 999999999999}]}"#,
        r#"{"name": "look", "files": [{"path": "/", "access": "rw"}]}"#,
        r#"{"name": "look", "files": [{"path": "/var", "access": "rw"}]}"#,
        r#"{"name": "look", "files": [{"path": "/var/lib/../etc", "access": "ro"}]}"#,
        r#"{"name": "look", "files": [{"path": "relative/x", "access": "ro"}]}"#,
        r#"{"name": "look", "files": [{"path": "${NOT_SET}/x", "access": "ro"}]}"#,
        r#"{"name": "look", "exec": ["sh"]}"#,
        r#"{"name": "look", "exec": ["/bin/bash"]}"#,
        r#"{"name": "look", "exec": ["systemd-run"]}"#,
        r#"{"name": "look", "exec": ["git;rm"]}"#,
        r#"{"name": "look", "units": {"prefix": "nixos-", "programs": []}}"#,
        r#"{"name": "look", "units": {"prefix": "losos-x", "programs": []}}"#,
        r#"{"name": "look", "http": ["http://127.0.0.1:8082/api"]}"#,
        r#"{"name": "look", "http": ["ftp://x"]}"#,
        r#"{"name": "look", "http": ["http://user@x"]}"#,
        r#"{"name": "look", "locks": ["State"]}"#,
        r#"{"name": "look", "timers": [{"name": "x", "every": 0}]}"#,
        r#"{"name": "look", "limits": {"memoryMiB": 0}}"#,
        r#"{"name": "look", "config": {"host-name": "someone"}}"#,
    ] {
        assert!(parse(bad).is_err(), "{bad} should be refused");
    }
}

#[test]
fn a_route_may_end_in_one_slash() {
    assert!(Rules::is_route_pattern("/api/basic/"));
    assert!(Rules::is_route_pattern("/api/basic/{page}"));
    for bad in ["/api//", "/api/x//", "/api//x", "/api/./"] {
        assert!(!Rules::is_route_pattern(bad), "{bad:?}");
    }
}

#[test]
fn expansion() {
    let e = Expand(&env);
    assert_eq!(e.string("a${LOSOS_STATE_DIR}b").unwrap(), "a/tmp/stateb");
    assert_eq!(e.string("${UNSET:-x/y}").unwrap(), "x/y");
    assert_eq!(e.string("${EMPTY:-d}").unwrap(), "d");
    assert!(e.string("${UNSET}").is_err());
    assert!(e.string("${lower}").is_err());
    assert!(e.string("${OPEN").is_err());
    assert_eq!(e.string("plain").unwrap(), "plain");
}

#[test]
fn clean_paths() {
    assert!(Rules::is_clean_path("/var/lib/losos"));
    for bad in ["", "/", "var", "/a/", "/a//b", "/a/./b", "/a/../b", "/a\0"] {
        assert!(!Rules::is_clean_path(bad), "{bad:?}");
    }
}
