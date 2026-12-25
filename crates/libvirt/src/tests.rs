//! Against a daemon of the tests' own, which speaks the protocol from the
//! other end, and (ignored, `-- --ignored`) against the machine's libvirtd.

mod daemon;
mod devices;
mod live;
mod session;
mod storage;
mod transport;
mod upload;
