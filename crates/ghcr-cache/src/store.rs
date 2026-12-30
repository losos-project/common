//! A connection to the key-value store.

use std::{io, time::Duration};

use ghcr_cache_core::{Reply, StoreAddress};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time,
};

pub(crate) struct Store;

impl Store {
    /// Sends `commands` at once and reads one answer for each.
    pub(crate) async fn ask(
        address: &StoreAddress,
        commands: &[Vec<&str>],
    ) -> io::Result<Vec<Reply>> {
        let answers = time::timeout(Duration::from_secs(3), Self::exchange(address, commands));
        answers.await?
    }

    async fn exchange(address: &StoreAddress, commands: &[Vec<&str>]) -> io::Result<Vec<Reply>> {
        let mut stream = TcpStream::connect(address.host()).await?;
        if let Some(password) = address.password() {
            let login = Reply::command(&["AUTH", password]);
            if let [Reply::Refused(reason)] = &Self::talk(&mut stream, &login, 1).await?[..] {
                return Err(io::Error::other(reason.clone()));
            }
        }
        let bytes: Vec<u8> = commands
            .iter()
            .flat_map(|words| Reply::command(words))
            .collect();
        Self::talk(&mut stream, &bytes, commands.len()).await
    }

    async fn talk(stream: &mut TcpStream, bytes: &[u8], count: usize) -> io::Result<Vec<Reply>> {
        stream.write_all(bytes).await?;
        let (mut received, mut replies) = (Vec::new(), Vec::new());
        while replies.len() < count {
            if let Some((reply, length)) = Reply::read(&received) {
                received.drain(..length);
                replies.push(reply);
            } else if stream.read_buf(&mut received).await? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
        Ok(replies)
    }
}
