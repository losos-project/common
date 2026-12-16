//! The six header words.

use super::{Limit, Procedure};
use crate::{Decoder, Encoder, Error, Result};

/// `enum virNetMessageType`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// A call.
    Call,
    /// The reply to one.
    Reply,
    /// A piece of a stream, which a call opened.
    Stream,
    /// A gap in a sparse stream.
    StreamHole,
}

impl Kind {
    /// The number in a header.
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            Kind::Call => 0,
            Kind::Reply => 1,
            Kind::Stream => 3,
            Kind::StreamHole => 6,
        }
    }
}

/// `enum virNetMessageStatus`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    /// The call worked.
    Ok,
    /// libvirt answered with an error.
    Error,
    /// More of a stream follows.
    Continue,
}

impl Status {
    /// The number in a header.
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            Status::Ok => 0,
            Status::Error => 1,
            Status::Continue => 2,
        }
    }
}

/// A message's six header words.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Header {
    /// The program number.
    pub program: u32,
    /// The protocol version, always 1.
    pub version: u32,
    /// The procedure number.
    pub procedure: i32,
    /// A [`Kind`]'s number.
    pub kind: u32,
    /// Which call a reply answers.
    pub serial: u32,
    /// A [`Status`]'s number.
    pub status: u32,
}

impl Header {
    /// The header of a call to `procedure`.
    #[must_use]
    pub fn call(procedure: Procedure, serial: u32) -> Header {
        Header {
            program: procedure.program().number(),
            version: 1,
            procedure: procedure.number(),
            kind: Kind::Call.number(),
            serial,
            status: Status::Ok.number(),
        }
    }

    /// The header of a piece of the stream that `call` opened.
    #[must_use]
    pub fn stream(call: &Header, kind: Kind, status: Status) -> Header {
        Header {
            kind: kind.number(),
            status: status.number(),
            ..*call
        }
    }

    /// The whole message: its length, this header and `body`.
    ///
    /// # Errors
    /// The message would be longer than libvirt takes.
    pub fn frame(&self, body: &[u8]) -> Result<Vec<u8>> {
        let length = 4 + Limit::Header.size() + body.len();
        if length > 4 + Limit::Message.size() {
            return Err(Error::too_long());
        }
        let mut message = Encoder::default();
        message
            .u32(u32::try_from(length).map_err(|_| Error::too_long())?)
            .u32(self.program)
            .u32(self.version)
            .i32(self.procedure)
            .u32(self.kind)
            .u32(self.serial)
            .u32(self.status);
        let mut message = message.finish();
        message.extend_from_slice(body);
        Ok(message)
    }

    /// Reads the six words from the start of a message past its length.
    ///
    /// # Errors
    /// The message ends first.
    pub fn read(from: &mut Decoder) -> Result<Header> {
        Ok(Header {
            program: from.u32()?,
            version: from.u32()?,
            procedure: from.i32()?,
            kind: from.u32()?,
            serial: from.u32()?,
            status: from.u32()?,
        })
    }

    /// Whether this ends the stream `call` opened, or fails it.
    #[must_use]
    pub fn closes(&self, call: &Header) -> bool {
        (self.kind == Kind::Stream.number() || self.kind == Kind::Reply.number())
            && self.serial == call.serial
            && self.program == call.program
            && self.procedure == call.procedure
    }

    /// Whether this is the reply to `call`. A keepalive or an event nobody
    /// asked for is not.
    #[must_use]
    pub fn answers(&self, call: &Header) -> bool {
        self.kind == Kind::Reply.number()
            && self.serial == call.serial
            && self.program == call.program
            && self.procedure == call.procedure
    }
}
