// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unit graph, read on files (4.3 and 4.4 of `docs/spec/graph.md`).

use super::edges::{Certainty, Edge};
use super::given::{File, Graph};

/// Returns the unit graph of `graph`: the same files and units, each file
/// joined by a certain edge to every file of its own unit, and each file of
/// one unit, or a file in none, joined to every file of another wherever an
/// edge of `graph` goes from the first to the second, certain where such an
/// edge is certain (4.3).
#[must_use]
pub fn unit_graph(graph: &Graph) -> Graph {
    let mut edges = Vec::new();
    for unit in graph.units() {
        for from in &unit.files {
            for to in &unit.files {
                edges.push(Edge::new(from, to, Certainty::Certain));
            }
        }
    }
    for edge in graph.edges() {
        for from in node(graph, &edge.from) {
            for to in node(graph, &edge.to) {
                edges.push(Edge::new(&from, &to, edge.certainty));
            }
        }
    }
    Graph::unchecked(graph.files().to_vec(), edges, graph.units().to_vec())
}

/// Returns the files that `file` is merged with: those of its unit, or the
/// file alone where it is in no unit.
fn node(graph: &Graph, file: &File) -> Vec<File> {
    graph
        .units()
        .iter()
        .find(|unit| unit.files.contains(file))
        .map_or_else(|| vec![file.clone()], |unit| unit.files.clone())
}
