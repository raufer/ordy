// SPDX-License-Identifier: MIT OR Apache-2.0
//! The snapshot: a frozen graph as one run of bytes. `layout.rs` states the
//! header, the table and the sections, and the version that this crate
//! writes; `write.rs` writes a graph's content as bytes;
//! `open.rs` reads the header and the table, and `check.rs` and `names.rs`
//! hold every section to what a reader will trust; `read.rs` reads a
//! section in place; `owned.rs` holds the bytes that a freeze gives;
//! `error.rs` says why bytes are no snapshot.
//!
//! What a snapshot keeps to, each with what holds it:
//!
//! - A snapshot is one run of bytes: a header of signature, major, minor
//!   and seal, a table, then its sections in the table's order, every
//!   number little-endian and of a fixed width. `layout.rs` states it.
//!   Held by `tests/golden.rs`, whose bytes are written out by hand.
//! - A reader refuses another major as soon as it reads it, and bytes that
//!   do not hold `facts`' seal, which finds damage and not forgery, before
//!   it reads the table; it reads every minor of its own, and ignores what
//!   a later minor appends, as `VERSION` says in `layout.rs`. Held by
//!   `tests/hostile.rs`, and by the golden.
//! - Opening holds everything that reading relies on, as `open.rs`,
//!   `check.rs` and `names.rs` list it, and allocates nothing, so that no
//!   bytes make a reader panic or read outside them, and what opens is,
//!   byte for byte, what a freeze of its own content writes. Held by the
//!   planted cases of `tests/`; nothing holds the allocations but those
//!   three files, which name no type that owns memory.
//! - The bytes are read where they lie, through `zerocopy`'s checked casts,
//!   as numbers of no alignment, so that a file mapped into memory is read
//!   as any other bytes; the crate holds no file. Held by `unsafe_code` and
//!   UNSAFE-001.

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
