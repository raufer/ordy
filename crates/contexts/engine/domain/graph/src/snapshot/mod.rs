// SPDX-License-Identifier: MIT OR Apache-2.0
//! The snapshot: a frozen graph as one run of bytes. `layout.rs` states the
//! header, the table and the sections, and the version that this crate
//! writes; `write.rs` writes a graph's content as bytes;
//! `open.rs` reads the header and the table, and `check.rs` and `names.rs`
//! hold every section to what a reader will trust; `read.rs` reads a
//! section in place; `owned.rs` holds the bytes that a freeze gives;
//! `error.rs` says why bytes are no snapshot.

mod check;
mod error;
mod layout;
mod names;
mod open;
mod owned;
mod read;
mod write;

#[cfg(test)]
mod tests;

pub use error::{Fault, OpenError};
pub use facts::Version;
pub use layout::{Section, VERSION};
pub use owned::Snapshot;

pub(crate) use layout::{EXTERNALS, NONE};
pub(crate) use open::opened;
pub(crate) use read::{Sections, between, place};
pub(crate) use write::{Arc, Content, written};
