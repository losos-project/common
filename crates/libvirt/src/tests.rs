//! Against a daemon of the tests' own, which speaks the protocol from the
//! other end, and (ignored, `-- --ignored`) against the machine's libvirtd.

mod daemon;
mod live;
mod session;
mod transport;
