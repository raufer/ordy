// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one check of the law that what a file names it reaches, so that each check of `what_a_file_names_it_reaches` is seen to fail at its own statement, and the mirror pair of imports and importers in `selectors_are_an_algebra`.

use crate::graph::{Edge, Files, Graph, IMPORT_STATEMENT};
use crate::laws::{Implementation, Model};
use crate::rules::{Breach, Forbids, Form, Holds, Judgment, OnUnits, Rule, State};
use crate::selector::{Selector, Unbound};

/// The one check that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hop {
    /// The imports of a set are its importers: selector 3.15, imports.
    Imports,
    /// The importers of a set are its imports: selector 3.15, importers,
    /// and the mirror pair of selector 3.14.
    Importers,
    /// A forbid with `direct = true` breaches where a file of the second
    /// set names a file of the member: rules 1.15.
    Direct,
}

/// The model, but wrong for its hop alone.
pub(crate) struct WrongHop(pub(crate) Hop);

/// Returns `selector` with each imports made importers, where `hop` is the
/// imports', or each importers made imports, where it is the importers'.
fn turned(selector: &Selector, hop: Hop) -> Selector {
    let part = |inner: &Selector| Box::new(turned(inner, hop));
    match selector {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::Member
        | Selector::Siblings => selector.clone(),
        Selector::Union(one, other) => Selector::Union(part(one), part(other)),
        Selector::Intersection(one, other) => Selector::Intersection(part(one), part(other)),
        Selector::Difference(one, other) => Selector::Difference(part(one), part(other)),
        Selector::Reach(set, own) => Selector::Reach(part(set), own.clone()),
        Selector::Dependents(set, own) => Selector::Dependents(part(set), own.clone()),
        Selector::Imports(set, own) if hop == Hop::Imports => Selector::Importers(part(set), *own),
        Selector::Importers(set, own) if hop == Hop::Importers => {
            Selector::Imports(part(set), *own)
        }
        Selector::Imports(set, own) => Selector::Imports(part(set), *own),
        Selector::Importers(set, own) => Selector::Importers(part(set), *own),
    }
}

/// Returns `graph` with each edge by an import statement turned around.
fn reversed(graph: &Graph) -> Graph {
    graph.with_edges(
        graph
            .edges()
            .iter()
            .map(|edge| {
                if edge.mechanism == IMPORT_STATEMENT {
                    Edge {
                        from: edge.to.clone(),
                        to: edge.from.clone(),
                        ..edge.clone()
                    }
                } else {
                    edge.clone()
                }
            })
            .collect(),
    )
}

impl Implementation for WrongHop {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, &turned(selector, self.0))
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        match (&rule.form, self.0) {
            (
                Form::Forbid {
                    forbids: Forbids::Naming,
                    ..
                },
                Hop::Direct,
            ) => Model.judge(&reversed(graph), rule),
            (Form::Forbid { .. } | Form::Acyclic { .. } | Form::Bound { .. }, _) => {
                Model.judge(graph, rule)
            }
        }
    }
    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, rule)
    }
    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(rule, base, head)
    }
}
