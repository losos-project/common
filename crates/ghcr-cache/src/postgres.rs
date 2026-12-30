//! A connection to a Postgres, made for one task and closed after it: a
//! hosted one that sleeps when nobody asks is billed for the time it is awake.

use std::io;

use ghcr_cache_core::PostgresAddress;
use rustls::ClientConfig;
use rustls_platform_verifier::ConfigVerifierExt;
use tokio_postgres::{Client, Config, Error};
use tokio_postgres_rustls::MakeRustlsConnect;

/// One database, and the certificates to check it with.
pub(crate) struct Postgres {
    address: Config,
    tls: MakeRustlsConnect,
}

impl Postgres {
    pub(crate) fn new(address: &PostgresAddress) -> io::Result<Postgres> {
        let tls = ClientConfig::with_platform_verifier().map_err(io::Error::other)?;
        Ok(Postgres {
            address: address.as_str().parse().map_err(io::Error::other)?,
            tls: MakeRustlsConnect::new(tls),
        })
    }

    /// Connects, and makes the `table` if it is not there yet.
    pub(crate) async fn connect(&self, table: &str) -> Result<Client, Error> {
        let (client, connection) = self.address.connect(self.tls.clone()).await?;
        actix_web::rt::spawn(connection);
        client
            .batch_execute(&format!("CREATE TABLE IF NOT EXISTS {table}"))
            .await?;
        Ok(client)
    }
}
