//! The command line, and that a directory anyone can write is refused.

use losos_plugin_run::{Job, Usage};
use std::ffi::OsString;

fn job(arguments: &[&str]) -> Result<Job, Usage> {
    Job::from_arguments(arguments.iter().map(OsString::from))
}

#[test]
fn a_job_has_a_name_a_root_and_a_directory() {
    assert!(job(&["lososd", "/nix/store", "/nix/store/abc"]).is_ok());
    assert_eq!(job(&["lososd", "/nix/store"]), Err(Usage));
    assert_eq!(job(&["lososd", "/a", "/a/b", "more"]), Err(Usage));
}

#[test]
fn plugins_that_can_be_changed_do_not_run() {
    let root = std::env::temp_dir().join(format!("losos-plugin-run-{}", std::process::id()));
    let plugins = root.join("plugins");
    std::fs::create_dir_all(&plugins).unwrap();
    let job = job(&["lososd", root.to_str().unwrap(), plugins.to_str().unwrap()]).unwrap();
    let refused = job.run().unwrap_err().to_string();
    std::fs::remove_dir_all(&root).unwrap();
    assert!(refused.contains("writable"), "{refused}");
}
