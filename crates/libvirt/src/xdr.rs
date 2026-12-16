//! The corner of XDR (RFC 4506) libvirt's protocol uses: big-endian 32-bit
//! words, and strings and opaque data padded to a whole number of words.

use crate::{Error, Result};

/// Builds a message body.
#[derive(Debug, Default)]
pub struct Encoder {
    bytes: Vec<u8>,
}

impl Encoder {
    /// An unsigned word.
    pub fn u32(&mut self, value: u32) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_be_bytes());
        self
    }

    /// A signed word.
    pub fn i32(&mut self, value: i32) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_be_bytes());
        self
    }

    /// An unsigned `hyper`.
    pub fn u64(&mut self, value: u64) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_be_bytes());
        self
    }

    /// A signed `hyper`.
    pub fn i64(&mut self, value: i64) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_be_bytes());
        self
    }

    /// A `string` or variable-length `opaque`: its length, its bytes, and
    /// zeros up to the next word. One over 4 GiB fails at the message limit.
    pub fn string(&mut self, value: &str) -> &mut Self {
        self.u32(u32::try_from(value.len()).unwrap_or(u32::MAX));
        self.fixed(value.as_bytes())
    }

    /// A fixed-length `opaque`: its bytes, padded, with no length.
    pub fn fixed(&mut self, value: &[u8]) -> &mut Self {
        self.bytes.extend_from_slice(value);
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        self
    }

    /// `remote_string`, XDR's optional string: a flag, then the string.
    pub fn optional_string(&mut self, value: Option<&str>) -> &mut Self {
        match value {
            Some(value) => self.u32(1).string(value),
            None => self.u32(0),
        }
    }

    /// The bytes so far.
    #[must_use]
    pub fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

/// Reads a message body. A message shorter or stranger than the protocol
/// allows is an error, never a panic: the bytes come from a socket.
#[derive(Debug)]
pub struct Decoder<'a> {
    rest: &'a [u8],
}

impl<'a> Decoder<'a> {
    /// Reads from the start of `bytes`.
    #[must_use]
    pub fn new(bytes: &'a [u8]) -> Decoder<'a> {
        Decoder { rest: bytes }
    }

    /// What has not been read yet.
    #[must_use]
    pub fn rest(&self) -> &'a [u8] {
        self.rest
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        if self.rest.len() < length {
            return Err(Error::protocol(format!(
                "a message ends {} bytes short",
                length - self.rest.len()
            )));
        }
        let (taken, rest) = self.rest.split_at(length);
        self.rest = rest;
        Ok(taken)
    }

    fn word(&mut self) -> Result<[u8; 4]> {
        <[u8; 4]>::try_from(self.take(4)?).map_err(|_| Error::protocol("a short word"))
    }

    /// An unsigned word.
    ///
    /// # Errors
    /// The message ends first.
    pub fn u32(&mut self) -> Result<u32> {
        self.word().map(u32::from_be_bytes)
    }

    /// A signed word.
    ///
    /// # Errors
    /// The message ends first.
    pub fn i32(&mut self) -> Result<i32> {
        self.word().map(i32::from_be_bytes)
    }

    /// XDR's `bool`, which libvirt only ever sends as 0 or 1.
    ///
    /// # Errors
    /// The message ends first, or the word is neither.
    pub fn bool(&mut self) -> Result<bool> {
        match self.u32()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(Error::protocol(format!("{other} is not a boolean"))),
        }
    }

    /// An element count no larger than `max`, as the protocol declares for
    /// each array (`domains<REMOTE_DOMAIN_LIST_MAX>`).
    ///
    /// # Errors
    /// The message ends first, or the count is above `max`.
    pub fn count(&mut self, max: u32) -> Result<usize> {
        let count = self.u32()?;
        if count > max {
            return Err(Error::protocol(format!(
                "a list of {count} where {max} is the most"
            )));
        }
        usize::try_from(count).map_err(|_| Error::protocol("a list too long to hold"))
    }

    /// A `string`, which must be UTF-8 and padded with zeros.
    ///
    /// # Errors
    /// The message ends first, or the bytes are not UTF-8.
    pub fn string(&mut self) -> Result<String> {
        let length = usize::try_from(self.u32()?)
            .map_err(|_| Error::protocol("a string too long to hold"))?;
        let bytes = self.take(length)?;
        self.take(length.next_multiple_of(4) - length)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| Error::protocol("a string that is not UTF-8"))
    }

    /// A fixed-length `opaque` of `N` bytes, and its padding.
    ///
    /// # Errors
    /// The message ends first.
    pub fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        let bytes = self.take(N.next_multiple_of(4))?;
        <[u8; N]>::try_from(&bytes[..N]).map_err(|_| Error::protocol("a short opaque"))
    }

    /// `remote_string`: a flag, then the string when the flag is set.
    ///
    /// # Errors
    /// The message ends first, or the string is not UTF-8.
    pub fn optional_string(&mut self) -> Result<Option<String>> {
        if self.bool()? {
            self.string().map(Some)
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests;
