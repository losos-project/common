//! The three routes, behind a stand-in sign-in.

use losos_logs::{Access, Catalogue, Gate, Journal, Logs, Request};
use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The spare key as a Bearer token, or an `admins` group.
struct Spare;

impl Gate for Spare {
    fn access(&self, req: &Request) -> Access {
        if req.header("authorization") == format!("Bearer {KEY}") {
            Access::Admin
        } else if req.header("remote-user").is_empty() {
            Access::Nobody
        } else if req
            .header("remote-groups")
            .split(',')
            .any(|g| g == "admins")
        {
            Access::Admin
        } else {
            Access::Refused
        }
    }

    fn secrets(&self) -> Vec<String> {
        vec![KEY.to_string()]
    }
}

fn logs(dir: &Path) -> Logs<Spare> {
    let bin = dir.join("journalctl");
    std::fs::write(
        &bin,
        concat!(
            "#!/bin/sh\n",
            "echo \"$@\" > \"$(dirname \"$0\")/args\"\n",
            r#"echo '{"__CURSOR":"s=1;i=2","__REALTIME_TIMESTAMP":"1761739201000000","MESSAGE":"token=s3cr3t up 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","PRIORITY":"6","_SYSTEMD_UNIT":"lososd.service","_PID":"42"}'"#,
            "\n",
            r#"echo '{"__CURSOR":"s=1;i=1","__REALTIME_TIMESTAMP":"1761739200000000","MESSAGE":"starting","PRIORITY":"5","_SYSTEMD_UNIT":"lososd.service","_PID":"42"}'"#,
            "\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    Logs::new(
        Journal::new(bin),
        Catalogue::single("lososd", "lososd.service"),
        Spare,
        "lososd",
    )
}

fn admin(query: &str) -> Request {
    Request::new(query).with_header("Authorization", &format!("Bearer {KEY}"))
}

fn args(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("args")).unwrap()
}

#[test]
fn the_api_wants_an_administrator() {
    let dir = tempfile::tempdir().unwrap();
    let l = logs(dir.path());
    assert_eq!(l.lines(&Request::new("")).status, 401);
    let guest = Request::new("")
        .with_header("Remote-User", "guest")
        .with_header("Remote-Groups", "viewers");
    let reply = l.lines(&guest);
    assert_eq!(reply.status, 403);
    assert_eq!(reply.body, json!({"error": "adminOnly"}).to_string());
    assert_eq!(l.api_download(&guest).status, 403);
}

#[test]
fn lines_come_oldest_first_and_redacted() {
    let dir = tempfile::tempdir().unwrap();
    let l = logs(dir.path());
    let req = Request::new("unit=lososd&priority=5&span=hour")
        .with_header("Remote-User", "matus")
        .with_header("Remote-Groups", "owner,admins");
    let reply = l.lines(&req);
    assert_eq!((reply.status, reply.no_store), (200, true));
    let v: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(v["lines"][0]["message"], "starting");
    assert_eq!(v["lines"][1]["message"], "token=[hidden] up [hidden]");
    assert_eq!(v["lines"][1]["pid"], 42);
    assert_eq!(v["newer"], "s=1;i=2");
    assert_eq!(v["sources"], json!(["lososd", "losos", "everything"]));
    let a = args(dir.path());
    for want in ["--priority=5", "--since=-1h", "--unit=lososd.service"] {
        assert!(a.contains(want), "{a}");
    }
}

#[test]
fn bad_filters_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let l = logs(dir.path());
    for q in [
        "unit=*",
        "priority=9",
        "span=year",
        "before=--merge",
        "limit=0",
    ] {
        assert_eq!(l.lines(&admin(q)).status, 400, "{q}");
    }
    assert_eq!(l.download("unit=*").status, 400);
}

#[test]
fn a_download_is_a_text_file() {
    let dir = tempfile::tempdir().unwrap();
    let l = logs(dir.path());
    let reply = l.api_download(&admin("unit=lososd"));
    assert_eq!(reply.status, 200);
    let name = reply.attachment.unwrap();
    assert!(name.starts_with("losos-lososd-"), "{name}");
    assert!(
        reply
            .body
            .contains(" lososd.service[42] notice: starting\n"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("token=[hidden] up"));
    assert!(!reply.body.contains(KEY));
}

#[test]
fn excerpts_are_for_the_machine_alone() {
    let dir = tempfile::tempdir().unwrap();
    let l = logs(dir.path());
    let forwarded = Request::new("unit=lososd").with_header("X-Losos-Front", "1");
    assert_eq!(l.excerpt(&forwarded).status, 404);
    assert_eq!(l.excerpt(&Request::new("unit=everything")).status, 400);
    let reply = l.excerpt(&Request::new("unit=lososd&until=1761739201000000&lines=10"));
    assert!(
        reply
            .body
            .contains("lososd.service[42] info: token=[hidden] up"),
        "{}",
        reply.body
    );
    let a = args(dir.path());
    assert!(a.contains("--until=@1761739201"), "{a}");
    assert!(!a.contains("--boot"), "{a}");
}

#[test]
fn params_take_the_readers_default_unit() {
    let dir = tempfile::tempdir().unwrap();
    let l = logs(dir.path());
    let p = l.params("", losos_logs::Limit::Page).unwrap();
    assert_eq!((p.filter.unit.as_str(), p.limit), ("lososd", 200));
    let p = l
        .params("limit=99999", losos_logs::Limit::Download)
        .unwrap();
    assert_eq!(p.limit, 20_000);
}
