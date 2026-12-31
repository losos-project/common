//! The known paths in a key-value store, in front of the lists in Postgres:
//! a proxy that starts again soon does not wake the database.

use std::{io, time::Duration};

use actix_web::{rt, web::Data};
use ghcr_cache_core::{Config, Reply, SharedList, StoreAddress};

use crate::{cache::Cache, store::Store};

pub struct Front {
    address: StoreAddress,
    key: String,
}

impl Front {
    /// None when no address is set.
    #[must_use]
    pub fn new(config: &Config) -> Option<Front> {
        let address = config.stores().front()?.clone();
        let key = format!("losos:paths:{}", config.repository());
        Some(Front { address, key })
    }

    /// Hands the paths in the store to the cache, and says whether there
    /// were any. When the store does not answer, there were none.
    pub async fn restore(&self, cache: &Cache) -> bool {
        let answer = Store::ask(&self.address, &[vec!["GET", &self.key]]).await;
        let known = match answer.as_deref() {
            Ok([Reply::Text(text)]) => SharedList::read(text),
            Ok(_nothing) => Vec::new(),
            Err(error) => {
                eprintln!("losos-ghcr-cache: the paths in the store were not read: {error}");
                Vec::new()
            }
        };
        let count = known.len();
        for (hash, artifact) in known {
            cache.know(hash, artifact, 7 * 60 * 60);
        }
        eprintln!("losos-ghcr-cache: {count} paths in the store");
        count > 0
    }

    /// Looks every minute whether the proxy knows more paths. The lists are
    /// read every six hours, first at the start unless `restored`.
    pub fn start(self, cache: Data<Cache>, restored: bool) {
        rt::spawn(async move {
            let (mut minute, mut saved) = (0u64, 0);
            loop {
                rt::time::sleep(Duration::from_mins(1)).await;
                minute += 1;
                let read = minute % 360 == 1 && !(restored && minute == 1);
                let known = cache.published();
                if known == 0 || (known == saved && !read) {
                    continue;
                }
                match self.save(&cache, read).await {
                    Ok(()) => saved = known,
                    Err(error) => {
                        eprintln!("losos-ghcr-cache: the paths were not stored: {error}");
                    }
                }
            }
        });
    }

    /// Puts the known paths into the store, for six hours when the lists were
    /// just `read`, otherwise for what is left of them.
    ///
    /// # Errors
    /// Returns an error when the store does not take them.
    pub async fn save(&self, cache: &Cache, read: bool) -> io::Result<()> {
        // Other programs can share the store, so the paths take 4 MB at most.
        let text = SharedList::text(cache.known(), 4_000_000);
        let mut command = vec!["SET", &self.key, &text];
        command.extend(if read {
            ["EX", "21600"]
        } else {
            ["XX", "KEEPTTL"]
        });
        match Store::ask(&self.address, &[command]).await?.as_slice() {
            [Reply::Refused(reason)] => Err(io::Error::other(reason.clone())),
            _ => Ok(()),
        }
    }
}
