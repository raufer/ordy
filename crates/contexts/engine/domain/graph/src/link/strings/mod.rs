// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file's strings, its calls that name modules and its declarations load besides what its import statements load: each dotted name that a string literal holds, that a folded string may be, that a call imports or that a declaration lists, and every file under a package that the start of an open folded string names or whose modules a call lists (2.69 to 2.76 and 2.83 to 2.85 of `docs/spec/graph.md`); and each call that loads a module whose name the file does not work out (2.86).
//!
//! Each name is read from the file's own facts and module name, and looked
//! up as an import of it is, so that a file's edges are found without
//! reading any other file's facts. `asked.rs` reads the names that a file
//! asks for; `edges.rs` looks each up and gives a builder its edges; and
//! `unresolved.rs` reads the calls whose names a file does not work out.

mod asked;
mod edges;
mod unresolved;

pub(super) use edges::give;
pub use edges::{DECLARED, DISCOVERY, STRING};
pub use unresolved::{Unresolved, unresolved};

#[cfg(test)]
mod tests;
