//! `losos-ghcr-cache`: the Nix cache proxy over a container registry.

#![forbid(unsafe_code)]

use std::{env, io};

use actix_web::web::Data;
use ghcr_cache_core::Config;
use listenfd::ListenFd;
use losos_ghcr_cache::{
    Cache, Cloner, Front, KeepAwake, Keeper, Page, ReleaseList, SeenList, Server, Stocker,
};

#[actix_web::main]
async fn main() -> io::Result<()> {
    let config =
        Config::from_pairs(env::vars_os().filter_map(|(name, value)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        }))
        .map_err(io::Error::other)?;
    let listener = Server::listener(&config, &mut ListenFd::from_env())?;
    eprintln!(
        "losos-ghcr-cache: serving {} on http://{}/",
        config.repository(),
        listener.local_addr()?
    );
    let page = Page::read(config.page_dir())?;
    KeepAwake::new(&config).map_err(io::Error::other)?.start();
    let (list, seen) = (ReleaseList::new(&config)?, SeenList::new(&config)?);
    let front = Front::new(&config);
    let cache = Data::new(Cache::new(config).map_err(io::Error::other)?);
    let cloner = Data::new(Cloner::new(cache.clone()));
    cloner.restore().await;
    let keeper = Data::new(Keeper::new(cache.clone())?);
    keeper.save().await;
    Keeper::start(keeper.clone());
    Stocker::new(cache.clone()).start(cloner.clone());
    let mut restored = false;
    if let Some(front) = front {
        restored = front.restore(&cache).await;
        front.start(cache.clone(), restored);
    }
    if let Some(seen) = seen {
        seen.start(cache.clone(), restored);
    }
    if let Some(list) = list {
        list.start(cache.clone(), restored);
    }
    Server::run(listener, cache.clone(), Data::new(page))?.await?;
    keeper.save().await;
    keeper.copy(true).await;
    Stocker::new(cache).leave().await;
    cloner.copy().await;
    Ok(())
}
