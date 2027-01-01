//! `losos-plugin-run NAME TRUSTED-ROOT PLUGIN-DIRECTORY`

use losos_plugin_run::Job;
use losos_trace::Stderr;
use std::process::ExitCode;

fn main() -> ExitCode {
    Stderr::init("info");
    let job = match Job::from_arguments(std::env::args_os().skip(1)) {
        Ok(job) => job,
        Err(usage) => {
            eprintln!("{usage}");
            return ExitCode::from(2);
        }
    };
    match job.run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            tracing::error!(%error, "no plugin ran");
            ExitCode::FAILURE
        }
    }
}
