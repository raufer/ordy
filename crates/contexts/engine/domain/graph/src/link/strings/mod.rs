// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file's strings and its declarations load besides what its import statements load: each dotted name that a string literal holds, that a folded string may be, or that a declaration lists, and every file under a package that the start of an open folded string names (2.69 to 2.76 of `docs/spec/graph.md`).
//!
//! Each name is read from the file's own facts and module name, and looked
//! up as an import of it is, so that a file's edges are found without
//! reading any other file's facts. `asked.rs` reads the names that a file
//! asks for; `edges.rs` looks each up and gives a builder its edges.

mod asked;
mod edges;

pub(super) use edges::give;
pub use edges::{DECLARED, STRING};

#[cfg(test)]
mod tests;
