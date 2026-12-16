//! `files`, through [`Files`] and the plugin's roots.

use super::HostState;
use crate::files::Files;
use crate::wit::Error;
use crate::wit::files::{Entry, Host, Metadata, WriteOptions};

/// One file call's outcome, as the bindings want it.
type Outcome<T> = wasmtime::Result<Result<T, Error>>;

impl HostState {
    fn files(&self) -> Files<'_> {
        Files(&self.plugin.manifest.files)
    }
}

impl Host for HostState {
    fn read(&mut self, path: String) -> Outcome<Vec<u8>> {
        Ok(self.noted("files.read", self.files().read(&path)))
    }

    fn read_tail(&mut self, path: String, max: u32) -> Outcome<Vec<u8>> {
        Ok(self.noted("files.read-tail", self.files().read_tail(&path, max)))
    }

    fn write(&mut self, path: String, data: Vec<u8>, options: WriteOptions) -> Outcome<()> {
        let r = self.files().write(&path, &data, &options);
        Ok(self.noted("files.write", r))
    }

    fn append(&mut self, path: String, data: Vec<u8>) -> Outcome<()> {
        Ok(self.noted("files.append", self.files().append(&path, &data)))
    }

    fn remove(&mut self, path: String) -> Outcome<()> {
        Ok(self.noted("files.remove", self.files().remove(&path)))
    }

    fn remove_tree(&mut self, path: String) -> Outcome<()> {
        Ok(self.noted("files.remove-tree", self.files().remove_tree(&path)))
    }

    fn rename(&mut self, src: String, dst: String) -> Outcome<()> {
        Ok(self.noted("files.rename", self.files().rename(&src, &dst)))
    }

    fn create_dir(&mut self, path: String, mode: Option<u32>) -> Outcome<()> {
        Ok(self.noted("files.create-dir", self.files().create_dir(&path, mode)))
    }

    fn read_dir(&mut self, dir: String) -> Outcome<Vec<Entry>> {
        Ok(self.noted("files.read-dir", self.files().read_dir(&dir)))
    }

    fn stat(&mut self, path: String) -> Outcome<Metadata> {
        Ok(self.noted("files.stat", self.files().stat(&path)))
    }
}
