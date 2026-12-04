// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is asked of a graph's routes: `walk.rs` the reach and the dependents of some files and external packages, by the routes that avoid a set, and the imports and the importers, one edge away; `chain.rs` the witness from one set to another, the chain that proves that the first reaches the second, on a graph or on a view, and to each node of the second set; `layers.rs` the layered search that gives it; and `reached.rs` what a question's reach or dependents holds, each member with how surely.

mod chain;
mod layers;
mod reached;
mod walk;

#[cfg(test)]
mod tests;

pub use chain::{Hop, Node, Witness};
pub use reached::{Direction, Reached};
pub(crate) use walk::{Nodes, Ways, dependents, importers, imports, reach};
