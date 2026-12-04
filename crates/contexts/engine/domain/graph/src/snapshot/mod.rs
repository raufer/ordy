// SPDX-License-Identifier: MIT OR Apache-2.0
//! The snapshot: a frozen graph as one run of bytes. `layout.rs` states the
//! header, the table and the sections, and the version that this crate
//! writes; `write.rs` writes a graph's content as bytes;
//! `open.rs` reads the header and the table, and `check.rs`, `rows.rs`
//! and `names.rs` hold every section to what a reader will trust, with the
//! one list of `bits.rs`;
//! `read.rs` reads a section in place; `owned.rs` holds a snapshot's
//! bytes, and `towards.rs` the edges by their target and `entering.rs`
//! those into each external package, which it derives from them on the
//! first ask; `error.rs` says why bytes are no snapshot.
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
//!   `check.rs`, `rows.rs` and `names.rs` list it, so that no bytes make a
//!   reader panic or read outside them, and what opens is, byte for byte,
//!   what a freeze of its own content writes. Held by the planted cases of
//!   `tests/`.
//! - Opening allocates one list alone, `bits.rs`' one bit for each target
//!   set or each file, whichever are more, so bounded by the bytes; `open.rs`,
//!   `check.rs`, `rows.rs`, `names.rs` and `read.rs` name no type that owns
//!   memory. Held by `tests/counts.rs`, which counts the bits and reads
//!   those five files.
//! - Opening's time is linear in the bytes, and in the edges of the runs of
//!   more than one edge row, one file's edge rows of one mechanism and one
//!   hop word: each file that such a run goes to is marked once, an edge row
//!   into one file with one mark, and a target set that several runs go to
//!   is read once for each. So the bytes alone do not bound it, and its worst
//!   shape is many runs into the same large target sets: `f` files whose
//!   runs each go into the same two target sets of `n / 2` files take bytes
//!   linear in `f + n` and `f × n` marks, the square of the bytes where `f`
//!   and `n` are alike. The graph's edges bound it, as they bound
//!   a walk that follows every edge one by one. Held by `tests/counts.rs`,
//!   which counts the marks on that shape and on drawn graphs.
//! - The bytes are read where they lie, through `zerocopy`'s checked casts,
//!   as numbers of no alignment, so that a file mapped into memory is read
//!   as any other bytes; the crate holds no file. Held by `unsafe_code` and
//!   UNSAFE-001.

mod bits;
mod check;
mod entering;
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

pub(crate) use entering::Entering;
pub(crate) use layout::{EXTERNALS, NONE, ONE_FILE};
pub(crate) use read::{Sections, Target, between, place, target, target_set};
pub(crate) use towards::{RowFrom, Towards};
pub(crate) use write::{Content, EdgeRow, Writer, written};
