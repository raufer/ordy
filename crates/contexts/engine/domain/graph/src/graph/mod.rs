// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph: a snapshot's bytes read in place. `view.rs` holds the
//! graph and how it is opened; `files.rs` reads its files, their paths and
//! their kinds; `edges.rs` the edges that go from a file and to it, and
//! the mechanisms' labels; `units.rs` its units; `modules.rs` the module
//! names of its files, and what a dotted name resolves to.

mod edges;
mod files;
mod modules;
mod units;
mod view;

#[cfg(test)]
mod tests;

pub use edges::Edges;
pub use modules::Resolved;
pub use view::Graph;
