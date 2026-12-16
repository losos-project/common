//! The connection: one unix socket, one call at a time.

use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    sync::Mutex,
};

use crate::{AuthType, Decoder, Encoder, Error, Header, Limit, Procedure, Result, Status};

/// A libvirt connection URI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Uri {
    /// The system daemon, the only one this speaks to.
    System,
}

impl Uri {
    /// The URI as libvirt writes it.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Uri::System => "qemu:///system",
        }
    }
}

/// A connection to libvirt's system daemon. Calls on one connection take
/// turns; open another to make them side by side.
#[derive(Debug)]
pub struct Connection {
    pub(crate) stream: Mutex<Stream>,
}

#[derive(Debug)]
pub(crate) struct Stream {
    pub(crate) socket: UnixStream,
    pub(crate) serial: u32,
    /// Set when a call died halfway, so the next one fails at once instead
    /// of reading the rest of the last one's reply as its own.
    pub(crate) broken: bool,
}

impl Connection {
    /// Opens `qemu:///system` through libvirtd's socket, or the modular
    /// daemon's. A read-only connection needs no permission and can only look.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn open(read_only: bool) -> Result<Connection> {
        let suffix = if read_only { "-ro" } else { "" };
        let socket = ["libvirt-sock", "virtqemud-sock"]
            .iter()
            .map(|name| PathBuf::from(format!("/run/libvirt/{name}{suffix}")))
            .find(|path| path.exists())
            .unwrap_or_else(|| PathBuf::from(format!("/run/libvirt/libvirt-sock{suffix}")));
        Connection::open_at(&socket, Uri::System, read_only)
    }

    /// Opens `uri` through the daemon listening on `socket`.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn open_at(socket: &Path, uri: Uri, read_only: bool) -> Result<Connection> {
        let connection = Connection {
            stream: Mutex::new(Stream {
                socket: UnixStream::connect(socket)?,
                serial: 0,
                broken: false,
            }),
        };
        connection.authenticate()?;
        let mut args = Encoder::default();
        args.optional_string(Some(uri.text()))
            .u32(u32::from(read_only));
        connection.call(Procedure::ConnectOpen, args)?;
        Ok(connection)
    }

    /// Asks what the daemon wants and gives it. A unix socket wants nothing,
    /// or polkit's say-so about this process, which it reads off the socket.
    fn authenticate(&self) -> Result<()> {
        let reply = self.call(Procedure::AuthList, Encoder::default())?;
        let mut reply = Decoder::new(&reply);
        let mut types = Vec::new();
        for _ in 0..reply.count(Limit::AuthTypes.get())? {
            types.push(reply.u32()?);
        }
        if types.is_empty() || types.contains(&AuthType::None.number()) {
            return Ok(());
        }
        if types.contains(&AuthType::Polkit.number()) {
            self.call(Procedure::AuthPolkit, Encoder::default())?;
            return Ok(());
        }
        Err(Error::Auth(format!(
            "only types {types:?} are on offer, and none is one this speaks"
        )))
    }

    /// One call: sends it, and returns the body of its reply, or the error
    /// libvirt answered with.
    pub(crate) fn call(&self, procedure: Procedure, args: Encoder) -> Result<Vec<u8>> {
        let mut stream = self
            .stream
            .lock()
            .map_err(|_| Error::protocol("a call panicked on this connection"))?;
        if stream.broken {
            return Err(Error::protocol(
                "an earlier call on this connection died halfway",
            ));
        }
        let result = stream.call(procedure, &args.finish());
        if matches!(result, Err(Error::Io(_) | Error::Protocol(_))) {
            stream.broken = true;
        }
        result
    }

    /// Closes the socket under the connection, as a stopped daemon does.
    #[cfg(test)]
    pub(crate) fn hang_up(&self) -> std::io::Result<()> {
        let stream = self.stream.lock().map_err(|_| std::io::ErrorKind::Other)?;
        stream.socket.shutdown(std::net::Shutdown::Both)
    }
}

impl Stream {
    fn call(&mut self, procedure: Procedure, body: &[u8]) -> Result<Vec<u8>> {
        self.serial = self.serial.wrapping_add(1);
        let call = Header::call(procedure, self.serial);
        self.socket.write_all(&call.frame(body)?)?;
        loop {
            let packet = self.read_packet()?;
            let mut reply = Decoder::new(&packet);
            let header = Header::read(&mut reply)?;
            if !header.answers(&call) {
                continue;
            }
            if header.version != call.version {
                return Err(Error::protocol(format!(
                    "protocol version {}",
                    header.version
                )));
            }
            return match header.status {
                status if status == Status::Ok.number() => Ok(reply.rest().to_vec()),
                status if status == Status::Error.number() => Err(Error::from_reply(&mut reply)),
                other => Err(Error::protocol(format!("reply status {other}"))),
            };
        }
    }

    /// The next message, without its length word.
    pub(crate) fn read_packet(&mut self) -> Result<Vec<u8>> {
        let mut length = [0; 4];
        self.socket.read_exact(&mut length)?;
        let length = usize::try_from(u32::from_be_bytes(length))
            .map_err(|_| Error::protocol("a message too long to hold"))?;
        // The length counts its own word.
        if !(4 + Limit::Header.size()..=4 + Limit::Message.size()).contains(&length) {
            return Err(Error::protocol(format!("a message of {length} bytes")));
        }
        let mut packet = vec![0; length - 4];
        self.socket.read_exact(&mut packet)?;
        Ok(packet)
    }
}
