// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two implementations of the pages wrong in the edges that they follow, each the model given another graph: one follows the edges that load later at import, and one lets a hop be as strong as the strongest hop of a route through it.

use model::graph::{dependents, reach};
use model::{
    Breach, Certainty, Edge, Files, Graph, Holds, Implementation, Judgment, Loads, Model, OnUnits,
    Rule, Selector, State, Unbound,
};

/// Wrong for 2.8 of the graph page: the model, given each graph with every
/// edge that loads later made to load at import.
pub(crate) struct LaterAtImport;

/// Wrong for 3.8 of the graph page: the model, given each graph with each
/// edge loading at the strongest hop word of the edges that share a route with
/// it, so that a route is as strong as the strongest hop of the routes
/// through its hops, and not as weak as its weakest.
pub(crate) struct StrongestHop;

/// Returns `graph` with `edges` in place of its own.
fn with(graph: &Graph, edges: Vec<Edge>) -> Graph {
    Graph::new(graph.files().to_vec(), edges, graph.units().to_vec())
        .unwrap_or_else(|_| graph.clone())
}

/// Returns `graph` with every edge that loads later made to load at import.
fn later_at_import(graph: &Graph) -> Graph {
    let edges = graph
        .edges()
        .iter()
        .map(|edge| Edge {
            loads: if edge.loads == Loads::Later {
                Loads::AtImport
            } else {
                edge.loads
            },
            ..edge.clone()
        })
        .collect();
    with(graph, edges)
}

/// Returns `graph` with each edge loading at the strongest hop word of the
/// edges that share a route with it, on every edge: itself, each edge whose
/// second file reaches its first file, and each edge whose first file its
/// second file reaches.
fn strongest_hop(graph: &Graph) -> Graph {
    let every = graph.view(Certainty::Possible);
    let edges = graph
        .edges()
        .iter()
        .map(|edge| {
            let before = dependents(&Files::from([edge.from.clone()]), &every);
            let after = reach(&Files::from([edge.to.clone()]), &every);
            let loads = graph
                .edges()
                .iter()
                .filter(|other| before.contains(&other.to) || after.contains(&other.from))
                .map(|other| other.loads)
                .fold(edge.loads, Ord::min);
            Edge {
                loads,
                ..edge.clone()
            }
        })
        .collect();
    with(graph, edges)
}

/// Writes the implementation of each wrong type, as the model asked of the
/// graph that its function makes.
macro_rules! the_model_on {
    ($($wrong:ident => $made:ident;)+) => {$(
        impl Implementation for $wrong {
            fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
                Model.select(&$made(graph), selector)
            }
            fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
                Model.judge(&$made(graph), rule)
            }
            fn holds(&self, rule: &Rule) -> Holds {
                Model.holds(rule)
            }
            fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
                Model.on_units(&$made(graph), rule)
            }
            fn compare(
                &self,
                rule: &Rule,
                base: &Graph,
                head: &Graph,
            ) -> Result<Vec<(Breach, State)>, Unbound> {
                Model.compare(rule, &$made(base), &$made(head))
            }
        }
    )+};
}

the_model_on! {
    LaterAtImport => later_at_import;
    StrongestHop => strongest_hop;
}
