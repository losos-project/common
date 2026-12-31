//! What the releases install, listed in Postgres: the proxy reads the list
//! when it starts, and then finds those paths without asking the registry.

use std::{io, time::Duration};

use actix_web::{rt, web::Data};
use ghcr_cache_core::{Artifact, Closure, Config, PathInfo};
use tokio::time;
use tokio_postgres::{Client, Error, Row};

use crate::{cache::Cache, postgres::Postgres};

/// One path of a release, and what the registry holds of it.
struct Listed<'closure> {
    path: &'closure str,
    info: &'closure PathInfo,
    held: Option<&'closure Artifact>,
}

impl<'closure> Listed<'closure> {
    fn new(
        path: &'closure str,
        info: &'closure PathInfo,
        held: Option<&'closure Artifact>,
    ) -> Self {
        Listed { path, info, held }
    }

    /// One value of each row: the whole list goes over in one statement.
    fn column<Value>(rows: &[Self], value: impl Fn(&Self) -> Value) -> Vec<Value> {
        rows.iter().map(value).collect()
    }

    fn size(bytes: u64) -> i64 {
        i64::try_from(bytes).unwrap_or(i64::MAX)
    }
}

/// The table of the paths, one row for each path of each release.
pub struct ReleaseList {
    postgres: Postgres,
    repository: String,
}

impl ReleaseList {
    /// None when no address is set.
    ///
    /// # Errors
    /// Returns an error when the address cannot be read.
    pub fn new(config: &Config) -> io::Result<Option<ReleaseList>> {
        let Some(address) = config.stores().list() else {
            return Ok(None);
        };
        Ok(Some(ReleaseList {
            postgres: Postgres::new(address)?,
            repository: config.repository().to_string(),
        }))
    }

    /// Reads the list every six hours, first now unless its paths are
    /// `restored`. Until it is read, and for a path that is not on it, the
    /// registry is asked as before.
    pub fn start(self, cache: Data<Cache>, restored: bool) {
        rt::spawn(async move {
            if restored {
                rt::time::sleep(Duration::from_hours(6)).await;
            }
            loop {
                let read = time::timeout(Duration::from_mins(1), self.read(&cache)).await;
                match read.map_err(|_late| "no answer in time".to_string()) {
                    Ok(Ok(paths)) => eprintln!("losos-ghcr-cache: {paths} paths listed"),
                    Ok(Err(error)) => Self::failed(&error.to_string()),
                    Err(late) => Self::failed(&late),
                }
                rt::time::sleep(Duration::from_hours(6)).await;
            }
        });
    }

    fn failed(reason: &str) {
        eprintln!("losos-ghcr-cache: the list was not read: {reason}");
    }

    /// Hands the paths of the three newest releases to the cache, for a
    /// little longer than it takes until they are read again.
    async fn read(&self, cache: &Cache) -> Result<usize, Error> {
        let query = "SELECT DISTINCT ON (hash) hash, narinfo, nar_digest, file_size
            FROM losos_ghcr_cache_paths
            WHERE repository = $1 AND narinfo IS NOT NULL AND release IN (
                SELECT release FROM losos_ghcr_cache_paths WHERE repository = $1
                GROUP BY release ORDER BY max(listed_at) DESC LIMIT 3)
            ORDER BY hash, listed_at DESC";
        let client = self.connect().await?;
        let rows = client.query(query, &[&self.repository]).await?;
        let mut listed = 0;
        for row in &rows {
            if let Some(artifact) = Self::artifact(row)? {
                cache.know(row.try_get(0)?, artifact, 7 * 60 * 60);
                listed += 1;
            }
        }
        Ok(listed)
    }

    fn artifact(row: &Row) -> Result<Option<Artifact>, Error> {
        let size: i64 = row.try_get(3)?;
        let size = u64::try_from(size).unwrap_or_default();
        Ok(Artifact::from_list(row.try_get(1)?, row.try_get(2)?, size))
    }

    /// Lists what `release` installs, in place of what was listed for it.
    /// `published` has what the registry holds of it, in the same order.
    ///
    /// # Errors
    /// Returns the database's error; the list is then as it was.
    pub async fn write(
        &self,
        release: &str,
        closure: &Closure,
        published: &[Option<Artifact>],
    ) -> Result<(), Error> {
        let mut client = self.connect().await?;
        let change = client.transaction().await?;
        let old = "DELETE FROM losos_ghcr_cache_paths WHERE repository = $1 AND release = $2";
        change.execute(old, &[&self.repository, &release]).await?;
        let rows: Vec<Listed<'_>> = closure
            .paths()
            .zip(published)
            .map(|((path, info), held)| Listed::new(path, info, held.as_ref()))
            .collect();
        change
            .execute(
                "INSERT INTO losos_ghcr_cache_paths (repository, release, hash, path,
                    nar_hash, nar_size, refs, narinfo, nar_digest, file_size)
                SELECT $1, $2, * FROM unnest($3::text[], $4::text[], $5::text[],
                    $6::bigint[], $7::text[], $8::text[], $9::text[], $10::bigint[])",
                &[
                    &self.repository,
                    &release,
                    &Listed::column(&rows, |row| Closure::hash(row.path)),
                    &Listed::column(&rows, |row| row.path),
                    &Listed::column(&rows, |row| row.info.nar_hash()),
                    &Listed::column(&rows, |row| Listed::size(row.info.nar_size())),
                    &Listed::column(&rows, |row| row.info.references()),
                    &Listed::column(&rows, |row| row.held.map(Artifact::narinfo)),
                    &Listed::column(&rows, |row| row.held.map(Artifact::nar_digest)),
                    &Listed::column(&rows, |row| {
                        row.held.map(|nar| Listed::size(nar.nar_size()))
                    }),
                ],
            )
            .await?;
        change.commit().await
    }

    async fn connect(&self) -> Result<Client, Error> {
        let table = "losos_ghcr_cache_paths (
            repository text, release text, hash text, path text NOT NULL,
            nar_hash text NOT NULL, nar_size bigint NOT NULL, refs text NOT NULL,
            narinfo text, nar_digest text, file_size bigint,
            listed_at timestamptz NOT NULL DEFAULT now(),
            PRIMARY KEY (repository, release, hash))";
        self.postgres.connect(table).await
    }
}
