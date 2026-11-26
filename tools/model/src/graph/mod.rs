// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph of `docs/spec/graph.md`: its files, edges and units as given, the certain and the possible graph, routes and the unit graph.
//!
//! `given.rs` holds a [`Graph`] as it is given, with each file's kind,
//! refuses one whose edges, units or test files name a file it lacks, and
//! reads it followed, as its files name, and as its source files or some
//! of its files alone;
//! `edges.rs` the two certainties, an edge's hop word and mechanism, a
//! point, the edges that a rule or a question follows, and a graph read as
//! one set of edges; `route.rs` reach, dependents, the chain, the components, imports
//! and importers; `units.rs` the unit graph.

mod edges;
mod given;
mod route;
mod units;

#[cfg(test)]
mod tests;

pub use edges::{
    Certainty, EVERY, Edge, Edges, Followed, IMPORT_STATEMENT, Loads, Mechanism, Point,
};
pub use given::{File, Files, Graph, Kind, Malformed, Unit};
pub use route::{chain, components, dependents, importers, imports, reach};
pub use units::unit_graph;
