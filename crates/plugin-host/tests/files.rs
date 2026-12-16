//! The `files` import: inside the roots, and not a step past them.

use losos_plugin_host::wit::Error;
use losos_plugin_host::wit::files::{Kind, WriteOptions};
use losos_plugin_host::{Access, FileRoot, Files};
use std::path::{Path, PathBuf};

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("losos-files-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(d.join("state")).unwrap();
    d
}

fn roots(base: &Path) -> Vec<FileRoot> {
    let root = |path: String, access| FileRoot {
        path,
        access,
        chown: vec![],
    };
    vec![
        root(format!("{}/state", base.display()), Access::Rw),
        root(format!("{}/state/sealed", base.display()), Access::Ro),
        root(format!("{}/one.json", base.display()), Access::Rw),
    ]
}

fn opts() -> WriteOptions {
    WriteOptions {
        mode: Some(0o600),
        owner: None,
        create_dirs: true,
    }
}

#[test]
fn files_inside_a_root_are_read_and_written() {
    let base = tmp("rw");
    let r = roots(&base);
    let f = Files(&r);
    let p = format!("{}/state/a/b.json", base.display());
    f.write(&p, b"{}", &opts()).unwrap();
    assert_eq!(f.read(&p).unwrap(), b"{}");
    let m = f.stat(&p).unwrap();
    assert_eq!(m.mode, 0o600);
    assert_eq!(m.kind, Kind::File);
    f.append(&p, b"x").unwrap();
    assert_eq!(f.read_tail(&p, 2).unwrap(), b"}x");
    let names: Vec<String> = f
        .read_dir(&format!("{}/state/a", base.display()))
        .unwrap()
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert_eq!(names, ["b.json"]);
    let one = format!("{}/one.json", base.display());
    f.write(&one, b"1", &opts()).unwrap();
    f.remove(&one).unwrap();
    assert!(matches!(f.remove(&one), Err(Error::NotFound)));
    assert!(matches!(f.read(&one), Err(Error::NotFound)));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn paths_outside_the_roots_are_denied() {
    let base = tmp("out");
    let r = roots(&base);
    let f = Files(&r);
    let b = base.display();
    for bad in [
        "/etc/shadow".to_string(),
        format!("{b}/stateful/x"),
        format!("{b}/state/../one.json"),
        format!("{b}/state//x"),
        format!("{b}/one.json/x"),
        format!("{b}/two.json"),
        "relative".to_string(),
    ] {
        assert!(matches!(f.read(&bad), Err(Error::Denied(_))), "{bad}");
    }
    // A narrower ro root inside an rw one holds.
    let sealed = format!("{b}/state/sealed/x");
    assert!(matches!(
        f.write(&sealed, b"", &opts()),
        Err(Error::Denied(_))
    ));
    // Handing a file to someone needs the root's say-so.
    let with_owner = WriteOptions {
        owner: Some(1000),
        ..opts()
    };
    let x = format!("{b}/state/x");
    assert!(matches!(
        f.write(&x, b"", &with_owner),
        Err(Error::Denied(_))
    ));
    // A root itself stays.
    let state = format!("{b}/state");
    assert!(matches!(f.remove_tree(&state), Err(Error::Denied(_))));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn a_symlink_below_a_root_is_not_followed() {
    let base = tmp("link");
    let r = roots(&base);
    let f = Files(&r);
    std::fs::write(base.join("secret"), "s").unwrap();
    std::os::unix::fs::symlink(base.join("secret"), base.join("state/link")).unwrap();
    std::os::unix::fs::symlink(&base, base.join("state/dir")).unwrap();
    let b = base.display();
    let link = format!("{b}/state/link");
    assert!(matches!(f.read(&link), Err(Error::Denied(_))));
    let through = format!("{b}/state/dir/secret");
    assert!(matches!(f.read(&through), Err(Error::Denied(_))));
    assert!(matches!(
        f.write(&link, b"x", &opts()),
        Err(Error::Denied(_))
    ));
    assert_eq!(std::fs::read_to_string(base.join("secret")).unwrap(), "s");
    std::fs::remove_dir_all(&base).ok();
}
