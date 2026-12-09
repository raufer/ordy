// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations of the pages wrong in the edges that they follow, the files that they judge or what they find to match nothing: one follows the edges that load later at import, one lets a hop be as strong as the strongest hop of a route through it, one takes a parent package for a name, each the model given another graph, one judges the tests of every rule, one names at every point, one ignores a universe that a rule names, one finds nothing to match nothing, one raises what matches nothing on a base, and one raises only what its base lacks too.

use model::graph::{IMPORT_STATEMENT, dependents, reach};
use model::{
    Breach, Certainty, Declared, Edge, Files, Followed, Forbids, Form, Graph, Holds,
    Implementation, Judgment, Loads, Model, OnUnits, Point, Rule, Selector, State, Unbound,
    Universe,
};

/// Wrong for 2.8 of the graph page: the model, given each graph with every
/// edge that loads later made to load at import.
pub(crate) struct LaterAtImport;

/// Wrong for 3.8 of the graph page: the model, given each graph with each
/// edge loading at the strongest hop word of the edges that share a route with
/// it, so that a route is as strong as the strongest hop of the routes
/// through its hops, and not as weak as its weakest.
pub(crate) struct StrongestHop;

/// Wrong for 2.13 of the graph page: the model, given each graph with each
/// edge by a parent package known by an import statement, so that a file
/// names the packages that it loads on the way.
pub(crate) struct ParentPackageNamed;

/// Wrong for 1.11 of the rules page: the model, asked each rule as judging
/// the tests too, so that a rule that says nothing of tests judges them.
pub(crate) struct TestsByDefault;

/// Wrong for 1.14 of the rules page: the model, asked each forbid with
/// `direct = true` up to `mentioned`, so that it names at every point.
pub(crate) struct NamesAtEveryPoint;

/// Wrong for 1.18 of the rules page: the model, asked each rule that names
/// its universe as saying nothing of tests, so that it judges the source
/// files alone.
pub(crate) struct NamedUniverseIgnored;

/// Wrong for 1.26 of the rules page: the model, but nothing of a declaration
/// matches nothing, so that no finding of the declarations is told.
pub(crate) struct NothingMatchesNothing;

/// Wrong for 7.5 of the rules page: the model, but what matches nothing on
/// the base is raised with what matches nothing on the head.
pub(crate) struct RaisedOfTheBase;

/// Wrong for 7.5 of the rules page: the model, but against a base it raises
/// only what matches nothing on the base too, so that what the base holds
/// silences a finding of the head.
pub(crate) struct OnlyWhatTheBaseLacksToo;

/// Returns `graph` with `edges` in place of its own, its test files, its
/// missing imports and its module names kept.
fn with(graph: &Graph, edges: Vec<Edge>) -> Graph {
    let named = graph.named_files().clone();
    Graph::new(graph.files().to_vec(), edges, graph.units().to_vec())
        .and_then(|made| made.with_tests(graph.tests().to_vec()))
        .and_then(|made| made.with_missing(graph.missing().to_vec(), named))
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

/// Returns `graph` with each edge by a parent package known by an import
/// statement.
fn parent_package_named(graph: &Graph) -> Graph {
    let edges = graph
        .edges()
        .iter()
        .map(|edge| Edge {
            mechanism: if edge.mechanism == "parent package" {
                IMPORT_STATEMENT.to_owned()
            } else {
                edge.mechanism.clone()
            },
            ..edge.clone()
        })
        .collect();
    with(graph, edges)
}

/// Returns `rule` judging the tests too.
fn with_tests(rule: &Rule) -> Rule {
    Rule {
        universe: Universe::WithTests,
        ..rule.clone()
    }
}

/// Returns `rule` up to `mentioned` where it is a forbid with `direct =
/// true`, and as it is otherwise.
fn at_every_point(rule: &Rule) -> Rule {
    match &rule.form {
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        } => Rule {
            followed: Followed {
                up_to: Point::Mentioned,
                mechanisms: rule.followed.mechanisms.clone(),
            },
            ..rule.clone()
        },
        Form::Forbid { .. } | Form::Acyclic { .. } | Form::Bound { .. } => rule.clone(),
    }
}

/// Returns `rule` saying nothing of tests where it names its universe, and
/// as it is otherwise.
fn unnamed(rule: &Rule) -> Rule {
    match &rule.universe {
        Universe::Named(_) => Rule {
            universe: Universe::Sources,
            ..rule.clone()
        },
        Universe::Sources | Universe::WithTests => rule.clone(),
    }
}

impl Implementation for NamedUniverseIgnored {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, &unnamed(rule))
    }
    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, &unnamed(rule))
    }
    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(&unnamed(rule), base, head)
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}

impl Implementation for NamesAtEveryPoint {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, &at_every_point(rule))
    }
    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, &at_every_point(rule))
    }
    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(&at_every_point(rule), base, head)
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}

impl Implementation for TestsByDefault {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, &with_tests(rule))
    }
    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, &with_tests(rule))
    }
    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(&with_tests(rule), base, head)
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}

/// Writes the implementation of each wrong type, as the model in every
/// answer but what of a declaration matches nothing, which its function
/// gives from the model's findings on the head and, where one is compared,
/// on the base.
macro_rules! the_model_but_for_what_matches_nothing {
    ($($wrong:ident => $told:expr;)+) => {$(
        impl Implementation for $wrong {
            fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
                Model.select(graph, selector)
            }
            fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
                Model.judge(graph, rule)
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
            fn declared(
                &self,
                rule: &Rule,
                base: Option<&Graph>,
                head: &Graph,
            ) -> Result<Declared, Unbound> {
                let on_head = Model.declared(rule, None, head)?;
                let on_base = base
                    .map(|base| Model.declared(rule, None, base))
                    .transpose()?;
                let told: fn(Declared, Option<Declared>) -> Declared = $told;
                Ok(told(on_head, on_base))
            }
        }
    )+};
}

the_model_but_for_what_matches_nothing! {
    NothingMatchesNothing => |_, _| Declared::new();
    RaisedOfTheBase => |on_head, on_base| {
        on_head.union(&on_base.unwrap_or_default()).cloned().collect()
    };
    OnlyWhatTheBaseLacksToo => |on_head, on_base| match on_base {
        Some(on_base) => on_head.intersection(&on_base).cloned().collect(),
        None => on_head,
    };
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
            fn declared(
                &self,
                rule: &Rule,
                base: Option<&Graph>,
                head: &Graph,
            ) -> Result<Declared, Unbound> {
                Model.declared(rule, base, head)
            }
        }
    )+};
}

the_model_on! {
    LaterAtImport => later_at_import;
    StrongestHop => strongest_hop;
    ParentPackageNamed => parent_package_named;
}
