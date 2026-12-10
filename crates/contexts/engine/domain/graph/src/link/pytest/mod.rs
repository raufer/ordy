// SPDX-License-Identifier: MIT OR Apache-2.0
//! What pytest loads for a file besides what the file's own statements load: each conftest whose folder holds the file, and, for a test module or a conftest, the package of each folder on the way of the import by which pytest loads it (2.63 to 2.67 of `docs/spec/graph.md`).
//!
//! The edges are read from the paths alone, each file's from its own path
//! and from which folders above it hold a conftest or an `__init__.py`,
//! so that a file's edges are found without reading any other file's.
//!
//! `folders.rs` reads which folders hold a conftest or an `__init__.py`,
//! and what each file loads by them; `edges.rs` gives a builder those
//! edges.

mod edges;
mod folders;

pub use edges::CONFTEST;
pub(crate) use edges::give;

#[cfg(test)]
mod tests;
