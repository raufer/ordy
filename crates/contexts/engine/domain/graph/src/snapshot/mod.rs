// SPDX-License-Identifier: MIT OR Apache-2.0
//! The snapshot: a frozen graph as one run of bytes. `layout.rs` states the
//! header, the table and the sections, and the version that this crate
//! writes; `write.rs` writes a graph's content as bytes;
//! `open.rs` reads the header and the table, and `check.rs`, `rows.rs`
//! and `names.rs` hold every section to what a reader will trust;
//! `read.rs` reads a section in place; `owned.rs` holds a snapshot's
//! bytes, and `towards.rs` the edges by their target that it derives from
//! them; `error.rs` says why bytes are no snapshot.

mod check;
mod error;
mod layout;
mod names;
mod open;
mod owned;
mod read;
mod rows;
mod towards;
mod write;

#[cfg(test)]
mod tests;

pub use error::{Fault, OpenError};
pub use facts::Version;
pub use layout::{Section, VERSION};
pub use owned::Snapshot;

pub(crate) use layout::{EXTERNALS, NONE};
pub(crate) use read::{Sections, between, place};
pub(crate) use towards::Towards;
pub(crate) use write::{Content, EdgeRow, written};
