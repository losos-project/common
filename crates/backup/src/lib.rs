//! Restic backups to an S3 bucket, the part every system shares.
//!
//! The copy is made by restic, run by the scripts of common's `backup`
//! module as a job of the system's own, such as a transient unit started
//! outside a daemon's sandbox. restic encrypts every chunk before it leaves
//! the machine, so the bucket only ever holds ciphertext. The repository
//! password is a file the job is given, such as a recovery code the owner
//! keeps elsewhere, so a new machine that knows it can restore.
//!
//! What lives here is the bucket ([`Bucket`]): the settings a person types,
//! checked field by field ([`BucketInput`], [`Invalid`]), and written as the
//! credential file the scripts read ([`Bucket::env_file`], only the
//! variables in [`Variable`]). The secret never reaches a log line
//! ([`Bucket`]'s `Debug`) or a page ([`Bucket::public`]). On AWS the data
//! packs can go to a Glacier class ([`StorageClass`]); restic keeps its own
//! metadata in Standard, so opening and checking stay instant, and a
//! restore from a class that needs a thaw asks AWS for it and waits.
//!
//! [`Report`] is what a finished backup leaves for the page, [`Failure`]
//! names restic's common refusals, and [`Kind`] names a job's unit.

mod bucket;
mod check;
mod class;
mod failure;
mod input;
mod job;
mod variable;

pub use bucket::Bucket;
pub use check::{Field, Invalid};
pub use class::StorageClass;
pub use failure::Failure;
pub use input::BucketInput;
pub use job::{Kind, Report};
pub use variable::Variable;
