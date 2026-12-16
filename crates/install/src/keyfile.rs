//! The LUKS key file: random bytes spelled in hex, NUL-free and newline-free.

use std::fs;
use std::io::Read;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use crate::Error;

/// The key file's sizes. The file is the hex spelling of [`Keyfile::Random`]
/// bytes, so it is [`Keyfile::Chars`] characters long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyfile {
    /// Random bytes drawn for a new key.
    Random = 2048,
    /// Characters in the file: two hex digits per byte.
    Chars = 4096,
}

impl Keyfile {
    /// The size as a count.
    #[must_use]
    pub fn count(self) -> usize {
        self as usize
    }

    /// The file's text for `random`: lowercase hex, no newline. disko formats
    /// through `<(echo -n "$(cat FILE)")`, which drops NULs and trailing
    /// newlines, while the initrd and `systemd-cryptenroll` read the file
    /// raw; hex is the same bytes to both.
    #[must_use]
    pub fn text(random: &[u8]) -> String {
        random
            .iter()
            .fold(String::with_capacity(random.len() * 2), |mut s, b| {
                s.push(char::from(b"0123456789abcdef"[usize::from(b >> 4)]));
                s.push(char::from(b"0123456789abcdef"[usize::from(b & 15)]));
                s
            })
    }

    /// Whether `text` is a key file this crate would write: exactly
    /// [`Keyfile::Chars`] lowercase hex digits and nothing else.
    #[must_use]
    pub fn is_valid(text: &[u8]) -> bool {
        text.len() == Keyfile::Chars.count()
            && text
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
    }

    /// Write a new key file at `path` from `entropy` (`/dev/urandom`), the
    /// directory 0700 and the file 0600. An existing file is kept: an
    /// install that runs again must open what the first run formatted.
    ///
    /// # Errors
    /// [`Error::Io`] when the directory, the entropy or the file fails.
    pub fn create(path: &Path, entropy: &mut impl Read) -> Result<bool, Error> {
        if path.exists() {
            return Ok(false);
        }
        if let Some(dir) = path.parent() {
            Keyfile::private_dir(dir)?;
        }
        let mut random = vec![0u8; Keyfile::Random.count()];
        entropy
            .read_exact(&mut random)
            .map_err(Error::io("reading random bytes for the key file"))?;
        let text = Keyfile::text(&random);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .map_err(Error::io(format!("creating {}", path.display())))?;
        std::io::Write::write_all(&mut file, text.as_bytes())
            .map_err(Error::io(format!("writing {}", path.display())))?;
        Ok(true)
    }

    /// Make `dir` and set it owner-only (0700).
    ///
    /// # Errors
    /// [`Error::Io`] when it cannot be made or its mode set.
    pub fn private_dir(dir: &Path) -> Result<(), Error> {
        let what = || format!("making {} owner-only", dir.display());
        fs::create_dir_all(dir).map_err(Error::io(what()))?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(Error::io(what()))
    }

    /// Copy a secret from `src` to `dst`, the directory 0700 and the file
    /// 0600.
    ///
    /// # Errors
    /// [`Error::Io`] when either the copy or a mode fails.
    pub fn copy(src: &Path, dst: &Path) -> Result<(), Error> {
        if let Some(dir) = dst.parent() {
            Keyfile::private_dir(dir)?;
        }
        let what = || format!("copying {} to {}", src.display(), dst.display());
        fs::copy(src, dst).map_err(Error::io(what()))?;
        fs::set_permissions(dst, fs::Permissions::from_mode(0o600)).map_err(Error::io(what()))
    }
}
