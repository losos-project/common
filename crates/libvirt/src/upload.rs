//! `virStorageVolUpload`: a volume gets the bytes of a reader.
//!
//! libvirt moves them as a stream: the call opens it, then each piece goes
//! in a message of its own, and an empty one with status OK ends it. A run
//! of zeros goes as a hole, so a sparse image stays sparse in the pool.

use std::io::{Read, Write};

use crate::{
    Connection, Decoder, Encoder, Error, Header, Kind, Procedure, Result, Status, Volume,
    connection::Stream,
};

/// What `virStorageVolUpload` sends of the reader.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sparse {
    /// Every byte, zeros too.
    No,
    /// Runs of zeros as holes, which libvirt skips over.
    Yes,
}

impl Sparse {
    /// The bit in the call's flags word, `VIR_STORAGE_VOL_UPLOAD_SPARSE_STREAM`.
    #[must_use]
    pub fn bit(self) -> u32 {
        match self {
            Sparse::No => 0,
            Sparse::Yes => 1,
        }
    }
}

/// The most one stream message carries: the protocol's older payload bound,
/// which every daemon takes.
const PIECE: usize = 65_536;

impl Connection {
    /// Writes everything `from` has into `volume`, from its start.
    ///
    /// # Errors
    /// The reader, the socket, or what the daemon says.
    pub fn upload_volume(
        &self,
        volume: &Volume,
        from: &mut impl Read,
        sparse: Sparse,
    ) -> Result<()> {
        let mut stream = self
            .stream
            .lock()
            .map_err(|_| Error::protocol("a call panicked on this connection"))?;
        if stream.broken {
            return Err(Error::protocol(
                "an earlier call on this connection died halfway",
            ));
        }
        let result = stream.upload(volume, from, sparse);
        if matches!(result, Err(Error::Io(_) | Error::Protocol(_))) {
            stream.broken = true;
        }
        result
    }
}

impl Stream {
    fn upload(&mut self, volume: &Volume, from: &mut impl Read, sparse: Sparse) -> Result<()> {
        // remote_storage_vol_upload_args { vol; unsigned hyper offset;
        // unsigned hyper length; unsigned int flags; }
        let mut args = Encoder::default();
        volume.encode(&mut args);
        args.u64(0).u64(0).u32(sparse.bit());
        self.serial = self.serial.wrapping_add(1);
        let call = Header::call(Procedure::StorageVolUpload, self.serial);
        self.socket.write_all(&call.frame(&args.finish())?)?;
        self.expect(&call, |header| header.kind == Kind::Reply.number())?;
        let mut hole = 0_u64;
        let mut piece = vec![0; PIECE];
        loop {
            let read = from.read(&mut piece)?;
            if read == 0 {
                break;
            }
            let piece = &piece[..read];
            if sparse == Sparse::Yes && piece.iter().all(|&byte| byte == 0) {
                hole += read as u64;
                continue;
            }
            if hole > 0 {
                self.send_hole(&call, hole)?;
                hole = 0;
            }
            self.send(&call, Kind::Stream, Status::Continue, piece)?;
        }
        if hole > 0 {
            self.send_hole(&call, hole)?;
        }
        self.send(&call, Kind::Stream, Status::Ok, &[])?;
        self.expect(&call, |header| header.closes(&call))
    }

    fn send_hole(&mut self, call: &Header, length: u64) -> Result<()> {
        // virNetStreamHole { hyper length; unsigned int flags; }
        let mut body = Encoder::default();
        body.i64(i64::try_from(length).map_err(|_| Error::too_long())?)
            .u32(0);
        self.send(call, Kind::StreamHole, Status::Continue, &body.finish())
    }

    fn send(&mut self, call: &Header, kind: Kind, status: Status, body: &[u8]) -> Result<()> {
        let header = Header::stream(call, kind, status);
        self.socket.write_all(&header.frame(body)?)?;
        Ok(())
    }

    /// Waits for the message that answers `call` (`wanted` says which it
    /// is), and fails with libvirt's error if that is what it carries.
    fn expect(&mut self, call: &Header, wanted: impl Fn(&Header) -> bool) -> Result<()> {
        loop {
            let packet = self.read_packet()?;
            let mut reply = Decoder::new(&packet);
            let header = Header::read(&mut reply)?;
            if !header.closes(call) || !wanted(&header) {
                continue;
            }
            return match header.status {
                status if status == Status::Ok.number() => Ok(()),
                status if status == Status::Error.number() => Err(Error::from_reply(&mut reply)),
                other => Err(Error::protocol(format!("status {other} of a stream"))),
            };
        }
    }
}
