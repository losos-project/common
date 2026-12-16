//! A machine, as libvirt names it.

use crate::{Decoder, Encoder, Result};

/// `remote_nonnull_domain`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Domain {
    /// The machine's name.
    pub name: String,
    /// Its UUID.
    pub uuid: [u8; 16],
    /// The running machine's id, and -1 for one that is not running.
    pub id: i32,
}

impl Domain {
    /// Writes the machine as a call's argument.
    pub fn encode(&self, to: &mut Encoder) {
        to.string(&self.name).fixed(&self.uuid).i32(self.id);
    }

    /// Reads a machine from a reply.
    ///
    /// # Errors
    /// The message ends first, or the name is not UTF-8.
    pub fn decode(from: &mut Decoder) -> Result<Domain> {
        Ok(Domain {
            name: from.string()?,
            uuid: from.fixed()?,
            id: from.i32()?,
        })
    }

    /// The body of the calls that take only a machine.
    pub(crate) fn args(&self) -> Encoder {
        let mut args = Encoder::default();
        self.encode(&mut args);
        args
    }
}
