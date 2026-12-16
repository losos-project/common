//! Where plugins load from: a sealed directory under the trusted root.

use losos_plugin_host::Trust;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// A throwaway "store": the mount and owner checks are off, because a test
/// can make neither.
fn store(tag: &str) -> (PathBuf, Trust) {
    let root = std::env::temp_dir().join(format!("losos-trust-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    (root.clone(), Trust::unchecked_mount(root))
}

fn put(path: &Path, body: &str, mode: u32) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn mode(dir: &Path, mode: u32) {
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn a_sealed_directory_loads() {
    let (root, trust) = store("sealed");
    let pkg = root.join("abc-plugins");
    put(&pkg.join("look.wasm"), "w", 0o444);
    put(&pkg.join("look.json"), "{}", 0o444);
    put(&pkg.join("README"), "x", 0o444);
    mode(&pkg, 0o555);
    let found = trust.discover(&pkg).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "look");
    mode(&pkg, 0o755);
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn a_writable_file_or_directory_is_refused() {
    let (root, trust) = store("writable");
    let pkg = root.join("abc-plugins");
    put(&pkg.join("look.wasm"), "w", 0o644);
    put(&pkg.join("look.json"), "{}", 0o444);
    mode(&pkg, 0o555);
    let e = trust.discover(&pkg).unwrap_err().to_string();
    assert!(e.contains("writable"), "{e}");
    mode(&pkg, 0o755);
    mode(&pkg.join("look.wasm"), 0o444);
    // The directory itself is writable: someone could swap the files.
    let e = trust.discover(&pkg).unwrap_err().to_string();
    assert!(e.contains("writable"), "{e}");
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn a_link_out_of_the_store_is_refused() {
    let (root, trust) = store("link");
    let outside = std::env::temp_dir().join(format!("losos-outside-{}", std::process::id()));
    put(&outside.join("evil.wasm"), "w", 0o444);
    let pkg = root.join("abc-plugins");
    std::fs::create_dir_all(&pkg).unwrap();
    std::os::unix::fs::symlink(outside.join("evil.wasm"), pkg.join("evil.wasm")).unwrap();
    put(&pkg.join("evil.json"), "{}", 0o444);
    mode(&pkg, 0o555);
    let e = trust.discover(&pkg).unwrap_err().to_string();
    assert!(e.contains("outside"), "{e}");
    mode(&pkg, 0o755);
    std::fs::remove_dir_all(&root).ok();
    std::fs::remove_dir_all(&outside).ok();
    // And the directory itself must be inside the root.
    let (root, trust) = store("dir");
    let e = trust
        .discover(&std::env::temp_dir())
        .unwrap_err()
        .to_string();
    assert!(e.contains("outside"), "{e}");
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn a_plugin_without_its_manifest_is_refused() {
    let (root, trust) = store("bare");
    let pkg = root.join("abc-plugins");
    put(&pkg.join("look.wasm"), "w", 0o444);
    mode(&pkg, 0o555);
    let e = trust.discover(&pkg).unwrap_err().to_string();
    assert!(e.contains("look.json"), "{e}");
    mode(&pkg, 0o755);
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn the_sealed_rule_is_read_only_and_roots() {
    let t = Trust::sealed("/nix/store");
    assert_eq!(t.root, PathBuf::from("/nix/store"));
    assert!(t.read_only_mount && t.root_owned);
}
