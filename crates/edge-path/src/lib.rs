//! Which edge gateway to use: the path rule a box goes by, so that anything
//! else that picks an edge (the desktop's network machine) picks it the same
//! way. Everything here is pure: what an edge advertises
//! ([`Advert`]), what a scan found ([`EdgeStatus`]) and which edge is the
//! path ([`PathRule::choose`]). The I/O around it is the caller's.

mod advert;
mod bans;
mod choose;
mod cluster;
mod described;
mod edge;
mod gateway;
mod limit;
mod network;
mod path;
mod scan;
mod status;
mod text;

pub use advert::Advert;
pub use bans::Bans;
pub use cluster::ClusterView;
pub use described::{Described, OfficialPeer};
pub use edge::{Edge, Source, Tier};
pub use gateway::Gateway;
pub use limit::{Limit, TunnelPort};
pub use network::Net;
pub use path::{Chosen, EdgePath, PathRule};
pub use status::EdgeStatus;
pub use text::EdgeText;
