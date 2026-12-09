// SPDX-License-Identifier: MIT OR Apache-2.0
//! A first layer judged on an implementation of the pages: every answer held to what the case expects, each difference at its line, and nothing that compared nothing a pass.

use std::panic::{AssertUnwindSafe, catch_unwind};

use model::{
    Breach, Compared, Declared, Holds, Implementation, Judgment, OnUnits, Rule, State, Step,
};
use replay::cases::Block;
use toml::de::DeTable;

use super::expected::{Judged, Selected, judged, name_of, selected, side_of};
use super::fields::{At, Fields, list};
use super::graphs::{Graphs, graphs, known};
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
    let known = known(&graphs);
    let mut rules = Vec::new();
    if let Some(given) = fields.optional("rules") {
        for item in list(at, given)? {
            let (declared, start) = rule(at, item, &known)?;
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
            sets.push(selected(at, item, &known)?);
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

/// What an implementation answers of one rule: its judgment on the graph,
/// its comparison with the base where one is named, its states and then its
/// causes and what it pays, its sign, what the unit graph shows of it, and
/// what of its declaration matches nothing on the graph, against the base
/// where one is named.
type Answered = (
    Judgment,
    Option<(Vec<(Breach, State)>, Compared)>,
    Holds,
    OnUnits,
    Declared,
);

/// A breach that an implementation gives: the breach, its state where a
/// base is named, and its cause there.
type Given = (Breach, Option<State>, Option<Vec<Step>>);

/// Returns each difference between the judgment `expected` and what
/// `implementation` gives: its verdict, its breaches, each with its state
/// where a base is named and its cause where the case states one, what of
/// the base it pays, its judgment's list against its comparison's, the
/// rule's sign and what the unit graph shows of it where the case states
/// them, and what of its declaration matches nothing, whether the case
/// states it or not.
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
    let asked = catch_unwind(AssertUnwindSafe(|| -> Result<Answered, model::Unbound> {
        let judgment = implementation.judge(on, rule)?;
        let compared = match base.flatten() {
            Some(base) => Some((
                implementation.compare(rule, base, on)?,
                implementation.compared(rule, base, on, &model::rules::Moves::default())?,
            )),
            None => None,
        };
        Ok((
            judgment,
            compared,
            implementation.holds(rule),
            implementation.on_units(on, rule)?,
            implementation.declared(rule, base.flatten(), on)?,
        ))
    }));
    let (judgment, compared, holds, shown, unmatched) = match asked {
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
    let (stated, start) = &expected.matches_nothing;
    if unmatched != *stated {
        differences.push(at.fault(
            *start,
            &format!("Of the rule's declaration {unmatched:?} matches nothing on the graph, where the case states {stated:?}."),
        ));
    }
    if judgment.verdict != expected.verdict.0 {
        differences.push(at.fault(
            expected.verdict.1,
            &format!(
                "The verdict is {:?}, where the case expects {:?}.",
                judgment.verdict, expected.verdict.0
            ),
        ));
    }
    let given = listed(at, expected, judgment, compared, &mut differences);
    differences.extend(breaches(at, expected, given));
    if let Some((stated, start)) = expected.holds
        && stated != holds
    {
        differences.push(at.fault(
            start,
            &format!("The rule holds {holds:?}, where the case expects {stated:?}."),
        ));
    }
    if let Some((stated, start)) = expected.on_units
        && stated != shown
    {
        differences.push(at.fault(
            start,
            &format!(
                "The unit graph shows {shown:?} of the rule, where the case expects {stated:?}."
            ),
        ));
    }
    differences
}

/// Returns the breaches that the implementation gives for `expected`, each
/// with its state and its cause where a base is named, the cause of the
/// comparison's breach of its identity; where a base is named, a difference
/// goes to `differences` if the judgment lists other breaches than the
/// comparison, and for each difference of what it pays from what the case
/// states.
fn listed(
    at: At<'_>,
    expected: &Judged,
    judgment: Judgment,
    compared: Option<(Vec<(Breach, State)>, Compared)>,
    differences: &mut Vec<String>,
) -> Vec<Given> {
    match compared {
        Some((answered, compared)) => {
            differences.extend(paid_differences(at, expected, compared.paid.clone()));
            let mut listed: Vec<&Breach> = judgment.breaches.iter().collect();
            let mut stated: Vec<&Breach> = answered.iter().map(|(breach, _)| breach).collect();
            listed.sort_by(|one, other| one.identity.cmp(&other.identity));
            stated.sort_by(|one, other| one.identity.cmp(&other.identity));
            if listed != stated {
                differences.push(at.fault(
                    expected.start,
                    &format!("The implementation's judgment lists {listed:?}, and its comparison with the base gives {stated:?}: the two differ."),
                ));
            }
            answered
                .into_iter()
                .map(|(breach, state)| {
                    let cause = compared
                        .head
                        .iter()
                        .find(|stated| stated.breach.identity == breach.identity)
                        .map(|stated| stated.cause.clone());
                    (breach, Some(state), cause)
                })
                .collect()
        }
        None => judgment
            .breaches
            .into_iter()
            .map(|breach| (breach, None, None))
            .collect(),
    }
}

/// Returns each difference between the breaches of the base that
/// `expected` states to be paid and those that the implementation pays,
/// `paid`, where the case states them: a breach of the case that none paid
/// equals, at its line, and a breach paid that the case does not state, at
/// the judgment's line.
fn paid_differences(at: At<'_>, expected: &Judged, mut paid: Vec<Breach>) -> Vec<String> {
    let mut differences = Vec::new();
    if expected.paid.is_none() {
        return differences;
    }
    for (breach, start) in expected.paid.iter().flatten() {
        if let Some(found) = paid.iter().position(|other| other == breach) {
            paid.remove(found);
        } else {
            differences.push(at.fault(
                *start,
                &format!("The implementation pays no such breach: the case expects {breach:?} to be paid."),
            ));
        }
    }
    differences.extend(paid.iter().map(|breach| {
        at.fault(
            expected.start,
            &format!("The implementation pays a breach that the case does not state: {breach:?}."),
        )
    }));
    differences
}

/// Returns each difference between the breaches that `expected` lists and
/// those that the implementation `given`: a breach of the case that no
/// breach given equals, whole, with its state, and with its cause where the
/// case states one, at the breach's line; and a
/// breach given that the case does not list, at the judgment's line.
fn breaches(at: At<'_>, expected: &Judged, mut given: Vec<Given>) -> Vec<String> {
    let mut differences = Vec::new();
    let mut missed = Vec::new();
    for (breach, state, cause, start) in &expected.breaches {
        if let Some(found) = given.iter().position(|(other, at_state, caused)| {
            other == breach
                && at_state == state
                && cause
                    .as_ref()
                    .is_none_or(|cause| caused.as_ref() == Some(cause))
        }) {
            given.remove(found);
        } else {
            missed.push(&breach.identity);
            let same = given
                .iter()
                .find(|(other, _, _)| other.identity == breach.identity);
            let (stated, caused) = (
                same.map(|(other, at_state, _)| (other, at_state)),
                same.and_then(|(_, _, caused)| caused.as_ref()),
            );
            let fault = match cause {
                None => format!(
                    "The implementation gives no such breach: the case expects {breach:?} {state:?}, and for its identity the implementation gives {stated:?}."
                ),
                Some(cause) => format!(
                    "The implementation gives no such breach: the case expects {breach:?} {state:?} caused by {cause:?}, and for its identity the implementation gives {stated:?} caused by {caused:?}."
                ),
            };
            differences.push(at.fault(*start, &fault));
        }
    }
    for (breach, state, _) in given
        .iter()
        .filter(|(breach, _, _)| !missed.contains(&&breach.identity))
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
