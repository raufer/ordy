// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph of `docs/spec/graph.md`: its files, edges and units as given, the certain and the possible graph, routes and the unit graph.
//!
//! `given.rs` holds a [`Graph`] as it is given, refuses one whose edges or
//! units name a file it lacks, and reads it followed; `edges.rs` the two
//! certainties, an edge's hop word and mechanism, a point, the edges that a
//! rule or a question follows, and a graph read as one set of edges; `route.rs` reach,
//! dependents and the chain; `units.rs` the unit graph.

mod edges;
mod given;
mod route;
mod units;

#[cfg(test)]
mod tests;

pub use edges::{
    Certainty, EVERY, Edge, Edges, Followed, IMPORT_STATEMENT, Loads, Mechanism, Point,
};
pub use given::{File, Files, Graph, Malformed, Unit};
pub use route::{chain, dependents, reach};
pub use units::unit_graph;
