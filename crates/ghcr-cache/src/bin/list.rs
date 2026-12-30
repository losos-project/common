//! `losos-ghcr-cache-list RELEASE < PATHS.json`: lists what a release
//! installs, from `nix path-info --recursive --json --json-format 1`.

#![forbid(unsafe_code)]

use std::{
    env,
    io::{self, Read},
};

use ghcr_cache_core::{Closure, Config};
use losos_ghcr_cache::Publisher;

#[actix_web::main]
async fn main() -> io::Result<()> {
    let config =
        Config::from_pairs(env::vars_os().filter_map(|(name, value)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        }))
        .map_err(io::Error::other)?;
    let release = env::args().nth(1).filter(|name| !name.is_empty());
    let release = release.ok_or_else(|| io::Error::other("name the release"))?;
    let mut json = Vec::new();
    io::stdin().read_to_end(&mut json)?;
    let closure = Closure::parse(&json)
        .ok_or_else(|| io::Error::other("the input is no `nix path-info --json-format 1`"))?;
    let held = Publisher::new(&config)?.publish(&release, &closure).await?;
    let all = closure.paths().count();
    eprintln!("losos-ghcr-cache-list: {release}: {all} paths listed, {held} of them held here");
    Ok(())
}
