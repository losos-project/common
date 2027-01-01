//! The `files` import against a process with less that owns a directory.

use losos_plugin_host::wit::Error;
use losos_plugin_host::wit::files::WriteOptions;
use losos_plugin_host::{Access, FileRoot, Files};
use rustix::fs::{FileType, Mode, RenameFlags};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

/// A root with a directory in it, and a directory outside.
struct Fixture {
    base: PathBuf,
    roots: Vec<FileRoot>,
}

impl Fixture {
    fn new(tag: &str) -> Self {
        let base = std::env::temp_dir().join(format!("losos-race-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(base.join("state/dir")).unwrap();
        std::fs::create_dir_all(base.join("outside")).unwrap();
        let roots = vec![FileRoot {
            path: format!("{}/state", base.display()),
            access: Access::Rw,
            chown: vec![],
        }];
        Self { base, roots }
    }

    fn inside(&self, name: &str) -> String {
        format!("{}/state/{name}", self.base.display())
    }

    /// How many things lie outside.
    fn outside(&self) -> usize {
        let entries = std::fs::read_dir(self.base.join("outside")).unwrap();
        entries.count()
    }

    /// Swaps the directory with a link that leads outside, and back.
    fn swap(&self, here: &Path) {
        let dir = self.base.join("state/dir");
        let cwd = rustix::fs::CWD;
        rustix::fs::renameat_with(cwd, here, cwd, &dir, RenameFlags::EXCHANGE).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.base).ok();
    }
}

#[test]
fn a_directory_swapped_for_a_link_leads_nowhere() {
    let fixture = Fixture::new("swap");
    let link = fixture.base.join("state/link");
    std::os::unix::fs::symlink(fixture.base.join("outside"), &link).unwrap();
    let files = Files(&fixture.roots);
    let options = WriteOptions {
        mode: None,
        owner: None,
        create_dirs: true,
    };
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                fixture.swap(&link);
            }
        });
        for turn in 0..3000 {
            // Denied or done, by where the swap stands; never outside.
            let _ = files.append(&fixture.inside(&format!("dir/a{turn}")), b"x");
            let _ = files.create_dir(&fixture.inside(&format!("dir/d{turn}")), None);
            if turn % 10 == 0 {
                let _ = files.write(&fixture.inside(&format!("dir/w{turn}")), b"x", &options);
            }
        }
        done.store(true, Ordering::Relaxed);
    });
    assert_eq!(fixture.outside(), 0);
}

#[test]
fn a_fifo_is_refused_and_not_waited_for() {
    let fixture = Fixture::new("fifo");
    let path = fixture.inside("dir/pipe");
    let mode = Mode::from_raw_mode(0o600);
    rustix::fs::mknodat(rustix::fs::CWD, &path, FileType::Fifo, mode, 0).unwrap();
    let roots = fixture.roots.clone();
    let (answer, answers) = mpsc::channel();
    std::thread::spawn(move || {
        let files = Files(&roots);
        for result in [files.read(&path), files.read_tail(&path, 9)] {
            answer.send(result).ok();
        }
        answer.send(files.append(&path, b"x").map(|()| vec![])).ok();
    });
    for _ in 0..3 {
        let result = answers.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(result, Err(Error::Failed(_))));
    }
}
