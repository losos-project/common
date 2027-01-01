//! What a plugin's WebAssembly is turned into.

use crate::error::{LoadError, LoadResult};
use wasmtime::{Config, Engine};

/// What a plugin's WebAssembly is turned into when it is loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    /// The computer's own code. The process has to make memory executable
    /// while it runs.
    Native,
    /// Code that Wasmtime interprets, several times slower. It also runs
    /// where the system refuses that memory (`PR_SET_MDWE`, systemd's
    /// `MemoryDenyWriteExecute=`).
    Interpreted,
}

impl Code {
    /// An engine for it, whose calls can have a deadline.
    pub(super) fn engine(self) -> LoadResult<Engine> {
        let failed = |e: wasmtime::Error| LoadError::new(format!("starting Wasmtime: {e:?}"));
        let mut config = Config::new();
        config.epoch_interruption(true);
        if self == Code::Interpreted {
            // Pulley is the interpreter's name, and it has a target for each
            // size of pointer and order of bytes.
            let order = if cfg!(target_endian = "big") {
                "be"
            } else {
                ""
            };
            config
                .target(&format!("pulley{}{order}", usize::BITS))
                .map_err(failed)?;
        }
        Engine::new(&config).map_err(failed)
    }
}

#[cfg(test)]
mod tests;
