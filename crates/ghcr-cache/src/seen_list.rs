//! Every path the registry was asked for, listed in Postgres beside what
//! the releases install: a new proxy knows them without asking again.

use std::{io, sync::Arc, time::Duration};

use actix_web::{rt, web::Data};
use ghcr_cache_core::{Artifact, Awake, Config};
use tokio::time;
use tokio_postgres::{Client, Error};

use crate::{cache::Cache, clock::Clock, postgres::Postgres};

/// Written once a minute, and only when there is something new: a hosted
/// Postgres that sleeps when nobody asks is billed for the time it is awake.
pub struct SeenList {
    postgres: Postgres,
    repository: String,
    awake: Awake,
    waiting: Vec<(String, Arc<Artifact>)>,
}

impl SeenList {
    /// None when no address is set.
    ///
    /// # Errors
    /// Returns an error when the address cannot be read.
    pub fn new(config: &Config) -> io::Result<Option<SeenList>> {
        let Some(address) = config.stores().list() else {
            return Ok(None);
        };
        Ok(Some(SeenList {
            postgres: Postgres::new(address)?,
            repository: config.repository().to_string(),
            awake: Awake::default(),
            waiting: Vec::new(),
        }))
    }

    /// Reads the list every six hours, first now unless its paths are
    /// `restored`, and adds to it every minute.
    pub fn start(mut self, cache: Data<Cache>, restored: bool) {
        rt::spawn(async move {
            let mut minute = 0u64;
            loop {
                if minute.is_multiple_of(360) && !(restored && minute == 0) {
                    self.awake.woken(Clock::now());
                    let read = time::timeout(Duration::from_mins(1), self.read(&cache)).await;
                    if let Some(paths) = Self::done(read, "read") {
                        eprintln!("losos-ghcr-cache: {paths} paths seen before");
                    }
                }
                minute += 1;
                rt::time::sleep(Duration::from_mins(1)).await;
                self.add(&cache).await;
            }
        });
    }

    /// Adds what is new, unless the database had its share of the day.
    async fn add(&mut self, cache: &Cache) {
        self.waiting.extend(cache.take_fresh());
        self.waiting.truncate(20_000);
        let now = Clock::now();
        if self.waiting.is_empty() || !self.awake.may_wake(now) {
            return;
        }
        self.awake.woken(now);
        let written = time::timeout(Duration::from_secs(30), self.write()).await;
        if Self::done(written, "written").is_some() {
            self.waiting.clear();
        }
    }

    fn done<Value>(
        answer: Result<Result<Value, Error>, time::error::Elapsed>,
        what: &str,
    ) -> Option<Value> {
        let reason = match answer {
            Ok(Ok(value)) => return Some(value),
            Ok(Err(error)) => error.to_string(),
            Err(_late) => "no answer in time".to_string(),
        };
        eprintln!("losos-ghcr-cache: the paths seen were not {what}: {reason}");
        None
    }

    async fn read(&self, cache: &Cache) -> Result<usize, Error> {
        let query = "SELECT hash, narinfo, nar_digest, file_size FROM losos_ghcr_cache_seen
            WHERE repository = $1 ORDER BY seen_at DESC LIMIT 12000";
        let client = self.connect().await?;
        let rows = client.query(query, &[&self.repository]).await?;
        let mut known = 0;
        for row in &rows {
            let size: i64 = row.try_get(3)?;
            let size = u64::try_from(size).unwrap_or_default();
            let artifact = Artifact::from_list(row.try_get(1)?, row.try_get(2)?, size);
            if let Some(artifact) = artifact {
                cache.know(row.try_get(0)?, artifact, 7 * 60 * 60);
                known += 1;
            }
        }
        Ok(known)
    }

    /// One statement for all of them. What nobody asked the registry for in
    /// sixty days goes, so that the table stays small.
    async fn write(&self) -> Result<(), Error> {
        let mut rows: Vec<&(String, Arc<Artifact>)> = self.waiting.iter().collect();
        // The newest answer for a hash comes last, and only it counts.
        rows.reverse();
        rows.sort_by_key(|(hash, _nar)| hash);
        rows.dedup_by_key(|(hash, _nar)| hash);
        let hashes: Vec<&str> = rows.iter().map(|(hash, _nar)| hash.as_str()).collect();
        let narinfos: Vec<&str> = rows.iter().map(|(_hash, nar)| nar.narinfo()).collect();
        let digests: Vec<&str> = rows.iter().map(|(_hash, nar)| nar.nar_digest()).collect();
        let sizes: Vec<i64> = rows
            .iter()
            .map(|(_hash, nar)| i64::try_from(nar.nar_size()).unwrap_or(i64::MAX))
            .collect();
        let client = self.connect().await?;
        let query = "INSERT INTO losos_ghcr_cache_seen
                (repository, hash, path, narinfo, nar_digest, file_size)
            SELECT $1, hash, substring(narinfo FROM 'StorePath: ([^\n]*)'), narinfo, digest, size
            FROM unnest($2::text[], $3::text[], $4::text[], $5::bigint[])
                AS new(hash, narinfo, digest, size)
            ON CONFLICT (repository, hash) DO UPDATE SET narinfo = excluded.narinfo,
                nar_digest = excluded.nar_digest, file_size = excluded.file_size,
                seen_at = now()";
        let values: [&(dyn tokio_postgres::types::ToSql + Sync); 5] =
            [&self.repository, &hashes, &narinfos, &digests, &sizes];
        client.execute(query, &values).await?;
        let old = "DELETE FROM losos_ghcr_cache_seen WHERE seen_at < now() - interval '60 days'";
        client.execute(old, &[]).await?;
        Ok(())
    }

    async fn connect(&self) -> Result<Client, Error> {
        let table = "losos_ghcr_cache_seen (
            repository text, hash text, path text, narinfo text NOT NULL,
            nar_digest text NOT NULL, file_size bigint NOT NULL,
            seen_at timestamptz NOT NULL DEFAULT now(),
            PRIMARY KEY (repository, hash))";
        self.postgres.connect(table).await
    }
}
