//! The `exec` import: listed programs, a clean environment, deadlines.

use losos_plugin_host::wit::Error;
use losos_plugin_host::wit::exec::Command;
use losos_plugin_host::{ExecRule, Runner};
use std::time::{Duration, Instant};

fn cmd(program: &str, args: &[&str]) -> Command {
    Command {
        program: program.to_string(),
        args: args.iter().map(ToString::to_string).collect(),
        env: vec![],
        stdin: None,
        cwd: None,
        timeout_ms: None,
        uid: None,
    }
}

fn rules() -> Vec<ExecRule> {
    ["echo", "cat", "sleep", "printenv"]
        .iter()
        .map(|p| ExecRule {
            program: (*p).to_string(),
            uids: vec![],
        })
        .collect()
}

fn far() -> Instant {
    Instant::now() + Duration::from_secs(30)
}

#[test]
fn a_listed_program_runs() {
    let r = rules();
    let run = Runner {
        rules: &r,
        roots: &[],
    };
    let out = run.run(&cmd("echo", &["hi", "$HOME"]), far()).unwrap();
    assert_eq!(out.status, 0);
    assert_eq!(out.stdout, b"hi $HOME\n", "no shell expands anything");
    let mut c = cmd("cat", &[]);
    c.stdin = Some(b"piped".to_vec());
    assert_eq!(run.run(&c, far()).unwrap().stdout, b"piped");
}

#[test]
fn the_environment_is_clean() {
    let r = rules();
    let run = Runner {
        rules: &r,
        roots: &[],
    };
    // HOME is set for the test process, never passed on.
    let out = run.run(&cmd("printenv", &["HOME"]), far()).unwrap();
    assert_ne!(out.status, 0);
    assert_eq!(out.stdout, b"");
    let mut c = cmd("printenv", &["X"]);
    c.env = vec![("X".to_string(), "1".to_string())];
    assert_eq!(run.run(&c, far()).unwrap().stdout, b"1\n");
    for bad in ["PATH", "LD_PRELOAD", "A=B", ""] {
        let mut c = cmd("printenv", &[]);
        c.env = vec![(bad.to_string(), "x".to_string())];
        assert!(matches!(run.run(&c, far()), Err(Error::Denied(_))), "{bad}");
    }
}

#[test]
fn an_unlisted_program_or_user_is_denied() {
    let r = rules();
    let run = Runner {
        rules: &r,
        roots: &[],
    };
    for p in ["rm", "/bin/echo", "sh"] {
        assert!(matches!(
            run.run(&cmd(p, &[]), far()),
            Err(Error::Denied(_))
        ));
    }
    let mut c = cmd("echo", &[]);
    c.uid = Some(1000);
    assert!(matches!(run.run(&c, far()), Err(Error::Denied(_))));
    let mut c = cmd("echo", &[]);
    c.cwd = Some("/etc".to_string());
    assert!(matches!(run.run(&c, far()), Err(Error::Denied(_))));
}

#[test]
fn a_slow_program_is_killed_at_its_timeout() {
    let r = rules();
    let run = Runner {
        rules: &r,
        roots: &[],
    };
    let mut c = cmd("sleep", &["5"]);
    c.timeout_ms = Some(200);
    let started = Instant::now();
    assert!(matches!(run.run(&c, far()), Err(Error::TimedOut)));
    assert!(started.elapsed() < Duration::from_secs(3));
    // The call's own deadline bounds it too.
    let started = Instant::now();
    let soon = Instant::now() + Duration::from_millis(200);
    assert!(matches!(
        run.run(&cmd("sleep", &["5"]), soon),
        Err(Error::TimedOut)
    ));
    assert!(started.elapsed() < Duration::from_secs(3));
}
