// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is asked of a graph's routes: `walk.rs` the reach and the dependents of some files and external packages, by the routes that avoid a set, and the imports and the importers, one edge away.

mod walk;

#[cfg(test)]
mod tests;

pub(crate) use walk::{Nodes, Ways, dependents, importers, imports, reach};
