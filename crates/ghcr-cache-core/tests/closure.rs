use ghcr_cache_core::{Artifact, Closure};

#[test]
fn what_nix_prints_is_read() {
    let hash = "a".repeat(32);
    let json = format!(
        r#"{{"/nix/store/{hash}-hello":{{"ca":null,"narHash":"sha256-x","narSize":7,
            "references":["/nix/store/x","/nix/store/y"],"ultimate":false}}}}"#
    );
    let closure = Closure::parse(json.as_bytes()).expect("a closure");
    let (path, info) = closure.paths().next().expect("a path");
    assert_eq!(Closure::hash(path), Some(hash.as_str()));
    assert_eq!((info.nar_hash(), info.nar_size()), ("sha256-x", 7));
    assert_eq!(info.references(), "/nix/store/x /nix/store/y");
}

#[test]
fn anything_else_is_no_closure() {
    let missing = format!(r#"{{"/nix/store/{}-gone":null}}"#, "a".repeat(32));
    let unnamed = r#"{"/nix/store/x":{"narHash":"","narSize":1,"references":[]}}"#;
    for json in ["", "{}", "[]", &missing, unnamed] {
        assert_eq!(Closure::parse(json.as_bytes()), None, "{json}");
    }
}

#[test]
fn a_listed_artifact_needs_a_nar_and_its_digest() {
    let (narinfo, digest) = (
        "URL: nar/a/b.nar.zst\n",
        format!("sha256:{}", "1".repeat(64)),
    );
    let listed = |narinfo: &str, digest: &str| {
        Artifact::from_list(narinfo.to_string(), digest.to_string(), 5)
    };
    let artifact = listed(narinfo, &digest).expect("an artifact");
    assert_eq!((artifact.nar_name(), artifact.nar_size()), ("b.nar.zst", 5));
    assert_eq!(artifact.narinfo(), narinfo);
    assert_eq!(listed(narinfo, "sha256:1"), None);
    assert_eq!(listed("StorePath: x\n", &digest), None);
}
