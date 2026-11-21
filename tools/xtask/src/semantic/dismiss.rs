// SPDX-License-Identifier: MIT OR Apache-2.0
//! Settles the units that fired against the dismissals of their file.
//!
//! A dismissal with a reason, directly above a unit that fires under the
//! rule it names, takes that unit away: it is counted, and never a finding.
//! Every dismissal of the file is read, and every other one is a finding of
//! [`LINT`], at its own line, so that none is silent:
//!
//! - one that names no rule that the file is put to;
//! - one that stands directly above no unit that its rule is asked of, or,
//!   for a rule of whole files, outside the comment lines that open the
//!   file;
//! - one that gives no reason, which dismisses nothing;
//! - one of a rule that does not fire there.
//!
//! A dismissal of a rule that was not answered is left as it is: the run
//! says of itself that it is not whole.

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

/// Settles the answers of the question at `index`, `ruled` holding the
/// answer of each of its rules, against the dismissals in its text.
#[must_use]
pub fn settle(index: usize, question: &Question<'_>, ruled: &[Option<Ruled>]) -> Dismissed {
    let mut settled = Dismissed::default();
    for (put, (asked, answers)) in question.puts.iter().zip(ruled).enumerate() {
        let answers = answers.iter().flat_map(|answers| &answers.answers);
        for answer in answers.filter(|answer| fires(asked.rule, answer)) {
            settled.stand.push(Fired {
                question: index,
                put,
                answer: answer.clone(),
            });
        }
    }
    let opening = marks::opening(&question.text);
    for mark in marks::all(&question.text) {
        let Some(put) = question
            .puts
            .iter()
            .position(|put| put.rule.id == mark.rule)
        else {
            settled.faults.push(fault(
                question,
                &mark,
                &format!(
                    "The dismissal names `{}`, which is no rule that the file is put to.",
                    mark.rule
                ),
                "Name a rule of `.perch/rules/` that covers the file, or remove the line.",
            ));
            continue;
        };
        let (Some(asked), Some(Some(answers))) = (question.puts.get(put), ruled.get(put)) else {
            continue;
        };
        // A dismissal of a rule of whole files stands over the file, from
        // its opening lines; any other, over the one unit directly below it.
        let whole = asked.rule.each == Each::File;
        let over: Vec<u32> = answers
            .answers
            .iter()
            .filter(|answer| !whole && marks::above(&question.text, answer.line).contains(&mark))
            .map(|answer| answer.line)
            .collect();
        let placed = if whole {
            opening.contains(&mark)
        } else {
            !over.is_empty()
        };
        apply(&mut settled, question, &mark, (put, whole, placed), &over);
    }
    settled
}

/// A finding at the line of `mark`.
fn fault(question: &Question<'_>, mark: &Mark, message: &str, fix: &str) -> Finding {
    Finding::new(LINT, &question.path, mark.line, message, fix)
}

/// Applies `mark`, a dismissal of the rule at `put`, which is one of
/// `whole` files or not, and is `placed` where such a dismissal stands or
/// not, to the units on the lines `over`, or to the file.
fn apply(
    settled: &mut Dismissed,
    question: &Question<'_>,
    mark: &Mark,
    (put, whole, placed): (usize, bool, bool),
    over: &[u32],
) {
    let rule = &mark.rule;
    let sign = marks::sign(&question.path);
    let fired = settled
        .stand
        .iter()
        .position(|fired| fired.put == put && (whole || over.contains(&fired.answer.line)));
    let (message, fix) = match (placed, whole, fired, &mark.reason) {
        (false, true, _, _) => (
            format!(
                "The dismissal of `{rule}`, a rule of whole files, stands outside the comment lines that open the file, and dismisses nothing."
            ),
            "Move the line among the comment lines that open the file, or remove it.".to_owned(),
        ),
        (false, false, _, _) => (
            format!(
                "The dismissal of `{rule}` stands directly above no unit that the rule is asked of, and dismisses nothing."
            ),
            "Write the line directly above its unit, with nothing between the two but comment lines and attributes, each on one line; or remove it.".to_owned(),
        ),
        (true, _, Some(at), Some(reason)) => {
            let fired = settled.stand.remove(at);
            settled.away.push((fired, reason.clone()));
            return;
        }
        (true, _, Some(_), None) => (
            format!("The dismissal of `{rule}` gives no reason, and dismisses nothing."),
            format!(
                "Write the reason after ` -- `, as `{sign} perch: ignore[{rule}] -- <why>`, or remove the line."
            ),
        ),
        (true, _, None, Some(_) | None) => (
            format!("The dismissal of `{rule}` stands where the rule does not fire."),
            "Remove the line: a dismissal stands only above what its rule fires on.".to_owned(),
        ),
    };
    settled.faults.push(fault(question, mark, &message, &fix));
}
