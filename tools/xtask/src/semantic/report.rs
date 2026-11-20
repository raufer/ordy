// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of a run: the finding that a unit becomes when it fires, and
//! the notes that count what was asked.

use crate::finding::Finding;
use crate::semantic::ask::{Answers, Question};
use crate::semantic::marks;
use crate::semantic::perch::{Answer, percent};
use crate::semantic::rules::{Each, Rule};

/// Holds what a run counted for one rule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// The units that perch read under the rule, kept answers among them.
    pub asked: u32,
    /// The units that fired and are the change's own: its findings.
    pub broken: u32,
    /// The units that fired under a dismissal with a reason.
    pub dismissed: u32,
    /// The units that fired, and fire on the base's text too.
    pub inherited: u32,
}

/// Returns whether `answer` fires under `rule`: the model is surer than the
/// rule's floor.
#[must_use]
pub fn fires(rule: &Rule, answer: &Answer) -> bool {
    answer.sure > rule.floor * 100
}

/// Returns the finding of a unit that fires: the rule's id, the unit's
/// place, how sure the model is, the rule's first sentence, and the two
/// ways out.
#[must_use]
pub fn finding(question: &Question<'_>, rule: &Rule, answer: &Answer) -> Finding {
    let sign = marks::sign(&question.path);
    let (subject, place) = match rule.each {
        Each::File => (
            "this file".to_owned(),
            "among the comment lines that open the file",
        ),
        Each::Method | Each::Test => (
            format!("`{}`", answer.unit),
            "directly above it, with nothing between the two but comment lines and attributes",
        ),
    };
    Finding::new(
        &rule.id,
        &question.path,
        answer.line,
        &format!(
            "The model is {}% sure that {subject} breaks the rule, whose floor is {}%: {}",
            percent(answer.sure),
            rule.floor,
            rule.sentence()
        ),
        &format!(
            "Change {subject} so that the rule holds. Where the model is wrong, write `{sign} perch: ignore[{}] -- <why>` on a line of its own {place}.",
            rule.id
        ),
    )
}

/// Returns one note for each rule that was asked of a unit, in the order of
/// the ids.
#[must_use]
pub fn tallied(tallies: &std::collections::BTreeMap<String, Tally>) -> Vec<String> {
    tallies
        .iter()
        .filter(|(_, tally)| tally.asked > 0)
        .map(|(rule, tally)| {
            format!(
                "`{rule}`: asked {}, broken {}, dismissed {}, inherited {}.",
                tally.asked, tally.broken, tally.dismissed, tally.inherited
            )
        })
        .collect()
}

/// Returns the note that says what a round of questions cost.
#[must_use]
pub fn asked(answers: &Answers) -> String {
    format!(
        "perch answered {} scan(s), with {} request(s) for ${:.6}; {} answer(s) were kept from an earlier run.",
        answers.scans, answers.requests, answers.cost, answers.recalled
    )
}
