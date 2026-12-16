//! Grow a mounted filesystem into its volume group's free extents.
//!
//! A system that leaves part of its LVM volume group unallocated (common's
//! disko module, `persist.fillPercent` below 100) can claim it later without
//! unmounting anything. The steps are, in this order:
//!
//! ```text
//!   lvextend           the logical volume takes the free extents
//!   cryptsetup resize  the LUKS mapping learns the volume got bigger
//!   resize2fs          the filesystem takes the new space, online
//! ```
//!
//! Getting the order wrong does not fail loudly. `resize2fs` asks the
//! *mapping* how big it is, so running it before `cryptsetup resize` reads
//! the old size and exits 0 with "Nothing to do!": the command succeeds and
//! the disk does not grow. So the plan is data ([`GrowAction`]) and the
//! order is asserted on it; the caller runs each step's argv.

mod plan;
mod volume;

pub use plan::{GrowAction, NoFreeExtents};
pub use volume::{VgFree, Volume};
