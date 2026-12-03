// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph: a snapshot's bytes read in place. `view.rs` holds the
//! graph and how it is opened; `files.rs` reads its files, their paths and
//! their kinds; `edges.rs` the edges that go from a file and to it, and
//! the mechanisms' labels; `units.rs` its units; `modules.rs` what the
//! dotted names give, and each file's module name; `outside.rs` the
//! external packages and the missing imports.

mod edges;
mod files;
mod modules;
mod outside;
mod units;
mod view;

#[cfg(test)]
mod tests;

pub use edges::Edges;
pub(crate) use edges::{Back, Onward};
pub use modules::{Given, Resolved, Several};
pub use outside::{External, Missing};
pub use view::Graph;
