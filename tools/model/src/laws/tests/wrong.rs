// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong in one place on purpose, so that the law that the place breaks is seen to fail, and one that crashes.

use std::collections::BTreeMap;

use crate::graph::{Certainty, File, Files, Graph, unit_graph};
use crate::laws::{Implementation, Model};
use crate::rules::{
    self, Breach, Holds, Identity, Judgment, Member, OnUnits, Proof, Rule, State, read,
};
use crate::selector::{Reading, Selector, Unbound};

/// Wrong for `selectors_are_an_algebra`: its dependents follow each edge forwards, as reach does.
pub(super) struct ForwardDependents;

/// Wrong for `verdicts_are_three_valued`: it reads every position of a rule on one graph, the
/// possible graph for its strict reading and the certain one for its
/// lenient reading, blind to the sign that a difference gives a place.
pub(super) struct SignBlind;

/// Wrong for `a_rule_holds_where_its_sign_says`: it says that every rule holds on smaller graphs.
pub(super) struct EveryRuleOnSmaller;

/// Wrong for `the_unit_graph_proves_kept_alone`: it judges every rule on the unit graph, whatever its sign.
pub(super) struct EveryRuleOnUnits;

/// Wrong for `no_answer_depends_on_order`: a forbid's chain is the first that a search following the
/// edges in the order given finds.
pub(super) struct GivenOrder;

/// Wrong for `a_head_is_compared_with_its_base_by_identity`: a head's breach is owed only where the base has the same
/// breach, its proof and certainty too.
pub(super) struct WholeBreach;

/// It crashes when asked to judge.
pub(super) struct Crashing;

/// Returns `selector` with each dependents made a reach.
fn forwards(selector: &Selector) -> Selector {
    match selector {
        Selector::Paths(_) | Selector::Unit(_) | Selector::Member | Selector::Siblings => {
            selector.clone()
        }
        Selector::Union(first, second) => Selector::union(forwards(first), forwards(second)),
        Selector::Intersection(first, second) => {
            Selector::intersection(forwards(first), forwards(second))
        }
        Selector::Difference(first, second) => {
            Selector::difference(forwards(first), forwards(second))
        }
        Selector::Reach(set) | Selector::Dependents(set) => Selector::reach(forwards(set)),
    }
}

impl Implementation for ForwardDependents {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, &forwards(selector))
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
}

impl Implementation for SignBlind {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        let (possible, certain) = (
            graph.view(Certainty::Possible),
            graph.view(Certainty::Certain),
        );
        let strict = read(
            rule,
            graph,
            Reading {
                positive: &possible,
                negative: &possible,
            },
        )?;
        let lenient = read(
            rule,
            graph,
            Reading {
                positive: &certain,
                negative: &certain,
            },
        )?;
        Ok(rules::judgment(strict, &lenient))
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

impl Implementation for EveryRuleOnSmaller {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, rule)
    }
    fn holds(&self, _rule: &Rule) -> Holds {
        Holds::OnSmaller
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

impl Implementation for EveryRuleOnUnits {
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
        let units = unit_graph(graph);
        let (possible, certain) = (
            units.view(Certainty::Possible),
            units.view(Certainty::Certain),
        );
        let found = read(rule, &units, rules::strict(&possible, &certain))?;
        Ok(if found.is_empty() {
            OnUnits::Kept
        } else {
            OnUnits::NotShown
        })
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

impl Implementation for GivenOrder {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        let mut judgment = Model.judge(graph, rule)?;
        for breach in &mut judgment.breaches {
            if let (
                Identity::Forbid {
                    member: Member::File(member),
                    reached,
                    ..
                },
                Proof::Chain(chain),
            ) = (&breach.identity, &mut breach.proof)
            {
                *chain = first_found(graph, breach.certainty, member, reached);
            }
        }
        Ok(judgment)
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

/// Returns the route from `from` to `to` that a search of the edges of
/// `certainty` finds, layer by layer, taking the edges in the order given.
fn first_found(graph: &Graph, certainty: Certainty, from: &File, to: &File) -> Vec<File> {
    let edges: Vec<(File, File)> = graph
        .edges()
        .iter()
        .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
        .map(|edge| (edge.from.clone(), edge.to.clone()))
        .collect();
    let mut before: BTreeMap<File, File> = BTreeMap::new();
    let mut layer = vec![from.clone()];
    while !layer.is_empty() && !before.contains_key(to) && from != to {
        let mut next = Vec::new();
        for file in &layer {
            for (leaves, enters) in &edges {
                if leaves == file && enters != from && !before.contains_key(enters) {
                    before.insert(enters.clone(), file.clone());
                    next.push(enters.clone());
                }
            }
        }
        layer = next;
    }
    let mut route = vec![to.clone()];
    while let Some(previous) = route.last().and_then(|last| before.get(last)) {
        route.push(previous.clone());
    }
    route.reverse();
    route
}

impl Implementation for WholeBreach {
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
        let before = Model.judge(base, rule)?.breaches;
        Ok(Model
            .judge(head, rule)?
            .breaches
            .into_iter()
            .map(|breach| {
                let state = if before.contains(&breach) {
                    State::Owed
                } else {
                    State::New
                };
                (breach, state)
            })
            .collect())
    }
}

impl Implementation for Crashing {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, _graph: &Graph, _rule: &Rule) -> Result<Judgment, Unbound> {
        panic!("the judge crashed")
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
