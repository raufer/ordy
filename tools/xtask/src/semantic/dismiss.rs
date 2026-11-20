// SPDX-License-Identifier: MIT OR Apache-2.0
//! Settles the units that fired against the dismissals of their file.
//!
//! A dismissal with a reason, above a unit that fires under the rule it
//! names, takes that unit away: it is counted, and never a finding. Every
//! other dismissal is a finding of [`LINT`], at its own line, so that none
//! is silent:
//!
//! - one that gives no reason, which dismisses nothing;
//! - one of a rule that does not fire there;
//! - one that names no rule that the file is put to.
//!
//! A dismissal is read only above a unit that perch named, and in the
//! opening lines of a file that is put to a rule of whole files.

use std::collections::BTreeSet;

use crate::finding::Finding;
use crate::semantic::LINT;
use crate::semantic::ask::Question;
use crate::semantic::change::Fired;
use crate::semantic::marks::{self, Mark};
use crate::semantic::perch::Ruled;
use crate::semantic::report::fires;
use crate::semantic::rules::Each;

/// Holds what the dismissals of one file made of the units that fired.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dismissed {
    /// The units that fired and that nothing dismisses.
    pub stand: Vec<Fired>,
    /// The units that a dismissal takes away, each with its reason.
    pub away: Vec<(Fired, String)>,
    /// A finding for each dismissal that dismisses nothing.
    pub faults: Vec<Finding>,
}

/// Names what a dismissal stands over.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Over {
    /// The whole file.
    File,
    /// The unit of this name.
    Unit(String),
}

/// Settles the answers of the question at `index`, `ruled` holding the
/// answer of each of its rules, against the dismissals in its text.
#[must_use]
pub fn settle(index: usize, question: &Question<'_>, ruled: &[Option<Ruled>]) -> Dismissed {
    let mut settled = Dismissed::default();
    let mut scopes: BTreeSet<(Over, u32)> = BTreeSet::new();
    for (put, (asked, answers)) in question.puts.iter().zip(ruled).enumerate() {
        let Some(answers) = answers else { continue };
        let whole = asked.rule.each == Each::File;
        if whole {
            scopes.insert((Over::File, 1));
        }
        for answer in &answers.answers {
            if !whole {
                scopes.insert((Over::Unit(answer.unit.clone()), answer.line));
            }
            if fires(asked.rule, answer) {
                settled.stand.push(Fired {
                    question: index,
                    put,
                    answer: answer.clone(),
                });
            }
        }
    }
    let mut matched = BTreeSet::new();
    let mut seen = Vec::new();
    for (over, line) in &scopes {
        let found = match over {
            Over::File => marks::opening(&question.text),
            Over::Unit(_) => marks::above(&question.text, *line),
        };
        for mark in found {
            seen.push(mark.clone());
            if apply(&mut settled, question, ruled, over, &mark) {
                matched.insert(mark.line);
            }
        }
    }
    for mark in seen {
        if matched.insert(mark.line) {
            settled.faults.push(Finding::new(
                LINT,
                &question.path,
                mark.line,
                &format!(
                    "The dismissal names `{}`, which is no rule that is asked there.",
                    mark.rule
                ),
                "Name a rule of `.perch/rules/` that covers what the line stands above, or remove the line.",
            ));
        }
    }
    settled
}

/// Applies one dismissal over `over`, and returns whether it names a rule
/// that was answered there.
fn apply(
    settled: &mut Dismissed,
    question: &Question<'_>,
    ruled: &[Option<Ruled>],
    over: &Over,
    mark: &Mark,
) -> bool {
    let whole = *over == Over::File;
    let Some(put) = question.puts.iter().zip(ruled).position(|(put, answers)| {
        put.rule.id == mark.rule && (put.rule.each == Each::File) == whole && answers.is_some()
    }) else {
        return false;
    };
    let of_mark = |fired: &Fired| {
        fired.put == put
            && match over {
                Over::File => true,
                Over::Unit(unit) => fired.answer.unit == *unit,
            }
    };
    let sign = marks::sign(&question.path);
    let fault =
        |message: &str, fix: &str| Finding::new(LINT, &question.path, mark.line, message, fix);
    match (settled.stand.iter().position(of_mark), &mark.reason) {
        (Some(at), Some(reason)) => {
            let fired = settled.stand.remove(at);
            settled.away.push((fired, reason.clone()));
        }
        (Some(_), None) => settled.faults.push(fault(
            &format!(
                "The dismissal of `{}` gives no reason, and dismisses nothing.",
                mark.rule
            ),
            &format!(
                "Write the reason after ` -- `, as `{sign} perch: ignore[{}] -- <why>`, or remove the line.",
                mark.rule
            ),
        )),
        (None, Some(_) | None) => settled.faults.push(fault(
            &format!(
                "The dismissal of `{}` stands where the rule does not fire.",
                mark.rule
            ),
            "Remove the line: a dismissal stands only above what its rule fires on.",
        )),
    }
    true
}
