use ghcr_cache_core::{Artifact, SharedList};

struct Path;

impl Path {
    fn held(name: &str, references: &str) -> Artifact {
        let narinfo = format!(
            "StorePath: /nix/store/{}-{name}\nURL: nar/{}.nar.zst\nCompression: zstd\nNarHash: sha256:00\nNarSize: 16\nReferences: {references}\nSig: key-1:AAAA\n",
            "a".repeat(32),
            "0".repeat(52)
        );
        let digest = format!("sha256:{}", "0".repeat(64));
        Artifact::from_list(narinfo, digest, 16).expect("an artifact")
    }
}

#[test]
fn paths_come_back_as_they_were() {
    let paths = [
        ("a", Path::held("one", "")),
        ("b", Path::held("two", "x y")),
    ];
    let text = SharedList::text(paths.iter().map(|(hash, held)| (hash, held)), 10_000);
    assert_eq!(SharedList::read(&text), paths);
}

#[test]
fn what_does_not_fit_is_left_out() {
    let paths = [("a", Path::held("one", "")), ("b", Path::held("two", ""))];
    let whole = SharedList::text(paths.clone(), 10_000);
    let text = SharedList::text(paths, whole.len() - 1);
    assert_eq!(SharedList::read(&text).len(), 1);
}

#[test]
fn text_that_is_no_list_has_no_paths() {
    for text in ["", "a", "a b c\nd\n\n", "\n\n\n\n"] {
        assert!(SharedList::read(text).is_empty(), "{text:?}");
    }
}
