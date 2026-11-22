// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one check of the law that a rule that says nothing of tests never judges one, so that each check of `a_rule_that_says_nothing_never_judges_a_test` is seen to fail at its own statement.

use crate::graph::{Files, Graph, unit_graph};
use crate::laws::{Implementation, Model};
use crate::rules::{self, Breach, Holds, Judgment, OnUnits, Rule, State, Universe, read};
use crate::selector::{Selector, Unbound};

/// The one check that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Judged {
    /// Every rule is judged with the tests too: rules 1.12.
    Tests,
    /// A rule's unit graph is made from every file of the graph, and read
    /// on the rule's universe: rules 6.5.
    Units,
}

/// The model, but wrong for its check alone.
pub(crate) struct WrongUniverse(pub(crate) Judged);

impl Implementation for WrongUniverse {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        match self.0 {
            Judged::Tests => Model.judge(
                graph,
                &Rule {
                    universe: Universe::WithTests,
                    ..rule.clone()
                },
            ),
            Judged::Units => Model.judge(graph, rule),
        }
    }
    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        match (self.0, Model.holds(rule)) {
            (Judged::Units, Holds::OnSmaller | Holds::OnBoth) => {
                let found = read(rule, &unit_graph(graph), rules::strict())?;
                Ok(if found.is_empty() {
                    OnUnits::Kept
                } else {
                    OnUnits::NotShown
                })
            }
            (Judged::Units, Holds::OnLarger | Holds::Unknown) | (Judged::Tests, _) => {
                Model.on_units(graph, rule)
            }
        }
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
