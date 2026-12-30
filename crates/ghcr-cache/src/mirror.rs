//! A copy of the totals in Postgres, for a store that keeps its data in
//! memory only and may lose it while no proxy runs.

use std::{io, time::Duration};

use ghcr_cache_core::{Counter, Counters};
use rustls::ClientConfig;
use rustls_platform_verifier::ConfigVerifierExt;
use tokio::{sync::Mutex, time};
use tokio_postgres::{Client, Config};
use tokio_postgres_rustls::MakeRustlsConnect;

use crate::{cache::Cache, clock::Clock};

/// What the copy is known to have.
#[derive(Default)]
struct Copied {
    /// Whether it was read since the start, or need not be.
    read: bool,
    /// When it was last written, in seconds since 1970.
    at: u64,
    rows: Vec<(&'static str, i64)>,
}

/// Written once an hour: a hosted Postgres that sleeps when nobody asks is
/// billed for the time it is awake.
pub(crate) struct Mirror {
    address: Config,
    tls: MakeRustlsConnect,
    copied: Mutex<Copied>,
}

impl Mirror {
    /// None when no address is set.
    pub(crate) fn new(cache: &Cache) -> io::Result<Option<Mirror>> {
        let Some(address) = cache.config().copy() else {
            return Ok(None);
        };
        let tls = ClientConfig::with_platform_verifier().map_err(io::Error::other)?;
        Ok(Some(Mirror {
            address: address.as_str().parse().map_err(io::Error::other)?,
            tls: MakeRustlsConnect::new(tls),
            copied: Mutex::new(Copied::default()),
        }))
    }

    /// Reads the copy once if it is `wanted`, then writes it at the start,
    /// each hour and when the proxy is `leaving`, if something was counted.
    pub(crate) async fn keep(&self, cache: &Cache, wanted: bool, leaving: bool) {
        let mut copied = self.copied.lock().await;
        copied.read |= !wanted;
        let step = self.step(cache, leaving, &mut copied);
        let done = time::timeout(Duration::from_secs(15), step).await;
        let done = done.map_err(|_late| "no answer in time".to_string());
        if let Err(error) = done.and_then(|done| done.map_err(|error| error.to_string())) {
            eprintln!("losos-ghcr-cache: the totals were not copied: {error}");
        }
    }

    async fn step(
        &self,
        cache: &Cache,
        leaving: bool,
        copied: &mut Copied,
    ) -> Result<(), tokio_postgres::Error> {
        let (counters, repository) = (cache.counters(), cache.config().repository());
        if !copied.read {
            Self::read(&self.connect().await?, counters, repository).await?;
            copied.read = true;
        }
        let rows = Self::rows(counters);
        if rows == copied.rows || !(leaving || Clock::now() >= copied.at + 3600) {
            return Ok(());
        }
        // A copy that fails is tried again in an hour, not every minute.
        copied.at = Clock::now();
        Self::write(&self.connect().await?, &rows, repository).await?;
        copied.rows = rows;
        Ok(())
    }

    async fn connect(&self) -> Result<Client, tokio_postgres::Error> {
        let (client, connection) = self.address.connect(self.tls.clone()).await?;
        actix_web::rt::spawn(connection);
        client
            .batch_execute(
                "CREATE TABLE IF NOT EXISTS losos_ghcr_cache_totals (
                    repository text, name text, value bigint NOT NULL,
                    PRIMARY KEY (repository, name))",
            )
            .await?;
        Ok(client)
    }

    fn rows(counters: &Counters) -> Vec<(&'static str, i64)> {
        let totals = Counter::all().map(|(counter, name)| (name, counters.get(counter)));
        let since = [("since", counters.since())];
        let rows = totals.into_iter().chain(since);
        rows.map(|(name, value)| (name, i64::try_from(value).unwrap_or(i64::MAX)))
            .collect()
    }

    async fn read(
        client: &Client,
        counters: &Counters,
        repository: &str,
    ) -> Result<(), tokio_postgres::Error> {
        let query = "SELECT name, value FROM losos_ghcr_cache_totals WHERE repository = $1";
        let rows = client.query(query, &[&repository]).await?;
        for row in &rows {
            let (name, value): (&str, i64) = (row.try_get(0)?, row.try_get(1)?);
            let value = u64::try_from(value).unwrap_or_default();
            if name == "since" {
                counters.began(value.min(counters.since()));
            }
            for (counter, known) in Counter::all() {
                if known == name {
                    counters.catch_up(counter, value);
                }
            }
        }
        Ok(())
    }

    /// Never lowers a total, so an old proxy that leaves late does no harm.
    async fn write(
        client: &Client,
        rows: &[(&str, i64)],
        repository: &str,
    ) -> Result<(), tokio_postgres::Error> {
        let (names, values): (Vec<&str>, Vec<i64>) = rows.iter().copied().unzip();
        let query = "INSERT INTO losos_ghcr_cache_totals AS held
            SELECT $1, name, value FROM unnest($2::text[], $3::bigint[]) AS new(name, value)
            ON CONFLICT (repository, name) DO UPDATE SET value = CASE held.name
                WHEN 'since' THEN LEAST(held.value, excluded.value)
                ELSE GREATEST(held.value, excluded.value) END";
        client
            .execute(query, &[&repository, &names, &values])
            .await?;
        Ok(())
    }
}
