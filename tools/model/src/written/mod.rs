// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written, read into its edges: each file's module name, the file that a dotted name gives, and what each import names (1.7 to 1.11 and 2.18 to 2.27 of `docs/spec/graph.md`).
//!
//! `codebase.rs` holds a [`Codebase`]: its files, its roots in their order,
//! and each [`Import`] as its statement writes it; `names.rs` a file's
//! module name and its package; `lookup.rs` what a dotted name gives, part
//! by part; `read.rs` the codebase as read, [`AsRead`]: the edges between files, the edges
//! into external packages, and each file's missing imports. Nothing here reads a file's text: an
//! import is given as written, with the hop word of where its statement
//! stands.

mod codebase;
mod lookup;
mod names;
mod read;

#[cfg(test)]
mod tests;

pub use codebase::{Codebase, Import, Imported, Origin, TOP};
pub use lookup::{Given, Looked, look_up};
pub use names::{module_name, package, writable};
pub use read::{AsRead, External, Missing, PARENT_PACKAGE, read};
