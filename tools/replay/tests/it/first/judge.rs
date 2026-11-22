// SPDX-License-Identifier: MIT OR Apache-2.0
//! A first layer judged on an implementation of the pages: every answer held to what the case expects, each difference at its line, and nothing that compared nothing a pass.

use std::panic::{AssertUnwindSafe, catch_unwind};

use model::{Breach, Implementation, Rule, State};
use replay::cases::Block;
use toml::de::DeTable;

use super::expected::{Judged, Selected, judged, name_of, selected, side_of};
use super::fields::{At, Fields, list};
use super::graphs::{Graphs, graphs};
use super::rules::rule;

/// What a first layer that held compared: how many judgments, and how many sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    /// The judgments compared.
    pub(crate) judged: usize,
    /// The sets compared.
    pub(crate) selected: usize,
}

/// A first layer as read: its graphs, its rules with the byte of each one's
/// id, and what it expects.
struct Layer {
    graphs: Graphs,
    rules: Vec<(Rule, usize)>,
    judged: Vec<Judged>,
    selected: Vec<Selected>,
}

/// Returns what the first layer `block` of the case at `case` compared, or
/// each failure, a line of the case: a block that cannot be read, a rule or
/// a selector whose answer differs, a rule judged nowhere, a layer that
/// expects nothing, and an implementation that crashed.
pub(crate) fn first_layer(
    case: &str,
    block: &Block,
    implementation: &dyn Implementation,
) -> Result<Held, Vec<String>> {
    let at = At {
        case,
        text: &block.text,
        line: block.line,
    };
    let layer = read(at).map_err(|fault| vec![fault])?;
    let mut failures = Vec::new();
    for expected in &layer.judged {
        failures.extend(judge(at, &layer, expected, implementation));
    }
    for expected in &layer.selected {
        failures.extend(select(at, &layer, expected, implementation));
    }
    if failures.is_empty() {
        Ok(Held {
            judged: layer.judged.len(),
            selected: layer.selected.len(),
        })
    } else {
        Err(failures)
    }
}

/// Returns the layer of the block at `at`, or its first fault.
fn read(at: At<'_>) -> Result<Layer, String> {
    let document = DeTable::parse(at.text).map_err(|error| {
        let start = error.span().map_or(0, |span| span.start);
        at.fault(
            start,
            &format!(
                "The block is no TOML that can be read: {}",
                error.message().trim()
            ),
        )
    })?;
    let mut fields = Fields::new(at, document.get_ref(), 0);
    let graphs = graphs(at, fields.required("graphs")?)?;
    let mut rules = Vec::new();
    if let Some(given) = fields.optional("rules") {
        for item in list(at, given)? {
            let (declared, start) = rule(at, item)?;
            if rules
                .iter()
                .any(|(other, _): &(Rule, usize)| declared.iter().any(|rule| rule.id == other.id))
            {
                return Err(at.fault(start, "Two rules of the layer have this id."));
            }
            rules.extend(declared.into_iter().map(|rule| (rule, start)));
        }
    }
    let mut expected = Vec::new();
    if let Some(given) = fields.optional("judged") {
        for item in list(at, given)? {
            expected.push(judged(at, item, &rules)?);
        }
    }
    let mut sets = Vec::new();
    if let Some(given) = fields.optional("selected") {
        for item in list(at, given)? {
            sets.push(selected(at, item)?);
        }
    }
    fields.done()?;
    if expected.is_empty() && sets.is_empty() {
        return Err(at.fault(
            0,
            "The first layer expects nothing: it holds no `judged` and no `selected`.",
        ));
    }
    for (index, (rule, start)) in rules.iter().enumerate() {
        if !expected.iter().any(|judged| judged.rule == index) {
            let side = side_of(rule).map_or_else(String::new, |side| {
                format!(" on its {} side", name_of(side))
            });
            return Err(at.fault(
                *start,
                &format!(
                    "The rule `{}`{side} is judged nowhere: each rule of a case is judged.",
                    rule.id
                ),
            ));
        }
    }
    for graph in expected
        .iter()
        .flat_map(|judged| [Some(&judged.on), judged.against.as_ref()])
        .chain(sets.iter().map(|set| Some(&set.on)))
        .flatten()
    {
        if !graphs.contains_key(graph) {
            return Err(at.fault(0, &format!("No graph of the layer is `{graph}`.")));
        }
    }
    Ok(Layer {
        graphs,
        rules,
        judged: expected,
        selected: sets,
    })
}

/// Returns each difference between the judgment `expected` and what
/// `implementation` gives.
fn judge(
    at: At<'_>,
    layer: &Layer,
    expected: &Judged,
    implementation: &dyn Implementation,
) -> Vec<String> {
    let base = expected.against.as_ref().map(|base| layer.graphs.get(base));
    let (Some((rule, _)), Some(on), None | Some(Some(_))) = (
        layer.rules.get(expected.rule),
        layer.graphs.get(&expected.on),
        base,
    ) else {
        return vec![at.fault(
            expected.start,
            "The judgment names a rule or a graph that the layer does not hold.",
        )];
    };
    let asked = catch_unwind(AssertUnwindSafe(|| {
        let judgment = implementation.judge(on, rule)?;
        let breaches: Vec<(Breach, Option<State>)> = match base.flatten() {
            Some(base) => implementation
                .compare(rule, base, on)?
                .into_iter()
                .map(|(breach, state)| (breach, Some(state)))
                .collect(),
            None => judgment
                .breaches
                .into_iter()
                .map(|breach| (breach, None))
                .collect(),
        };
        Ok((judgment.verdict, breaches))
    }));
    let (verdict, mut given) = match asked {
        Ok(Ok(answer)) => answer,
        Ok(Err(model::Unbound)) => {
            return vec![at.fault(expected.start, "The implementation judged no graph: the rule holds `self` or `siblings(self)` where no member is in hand.")];
        }
        Err(_) => {
            return vec![at.fault(
                expected.start,
                "The implementation crashed while it judged this rule.",
            )];
        }
    };
    let mut differences = Vec::new();
    if verdict != expected.verdict.0 {
        differences.push(at.fault(
            expected.verdict.1,
            &format!(
                "The verdict is {verdict:?}, where the case expects {:?}.",
                expected.verdict.0
            ),
        ));
    }
    let mut missed = Vec::new();
    for (breach, state, start) in &expected.breaches {
        if let Some(found) = given
            .iter()
            .position(|(other, at_state)| other == breach && at_state == state)
        {
            given.remove(found);
        } else {
            missed.push(&breach.identity);
            let same = given
                .iter()
                .find(|(other, _)| other.identity == breach.identity);
            differences.push(at.fault(
                *start,
                &format!("The implementation gives no such breach: the case expects {breach:?} {state:?}, and for its identity the implementation gives {same:?}."),
            ));
        }
    }
    for (breach, state) in given
        .iter()
        .filter(|(breach, _)| !missed.contains(&&breach.identity))
    {
        differences.push(at.fault(
            expected.start,
            &format!("The implementation gives a breach that the case does not list: {breach:?} {state:?}."),
        ));
    }
    differences
}

/// Returns the difference between the set `expected` and what
/// `implementation` names, if any.
fn select(
    at: At<'_>,
    layer: &Layer,
    expected: &Selected,
    implementation: &dyn Implementation,
) -> Option<String> {
    let (files, start) = &expected.files;
    let Some(on) = layer.graphs.get(&expected.on) else {
        return Some(at.fault(
            *start,
            "The set names a graph that the layer does not hold.",
        ));
    };
    let asked = catch_unwind(AssertUnwindSafe(|| {
        implementation.select(on, &expected.selector)
    }));
    match asked {
        Ok(Ok(named)) if &named == files => None,
        Ok(Ok(named)) => Some(at.fault(*start, &format!("The selector names {named:?}, where the case expects {files:?}."))),
        Ok(Err(model::Unbound)) => Some(at.fault(*start, "The implementation names no set: the selector holds `self` or `siblings(self)` where no member is in hand.")),
        Err(_) => Some(at.fault(*start, "The implementation crashed while it named this set.")),
    }
}
