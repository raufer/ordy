// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change is asked, and what each answer becomes.
//!
//! Every file that the change edited against its base, and that still
//! stands, is put to each rule that covers it, as it reads on disk
//! ([`questions`]). A unit that fires is then one of three things:
//!
//! - dismissed, when a dismissal with a reason stands directly above it
//!   ([`dismiss`]);
//! - inherited, when a unit of the same name also fires on the file's text
//!   at the base ([`based`]): it is shown in a note and never fails the run;
//! - a finding, under the rule's id, otherwise: what the change brought.
//!
//! The command's own findings, of [`LINT`]: everything of the rule files
//! and of their cases that is judged with no far side, whatever the change
//! touches ([`whole`]); a covered file that is a link or is not text; a
//! dismissal that no asking can make good; a rule's document that cannot be
//! sent;
//! and a rule that one run puts to more than [`CAP`] units. Each is a fault
//! of the tree that a machine knows, and fails the run under either mode.
//!
//! A rule of whole files that sends a document and has no labelled case,
//! such as one over a part's language, is judged on each file by two of
//! three askings, and no third is made where the first two agree
//! ([`thrice`]).
//!
//! A change that edits the rules is told so in a note ([`edited`]): the
//! base is asked under the head's rules. So is a rule that gates from the
//! change, a file of a labelled case that the change edits, and a file
//! whose text opens more tests than perch read ([`floor`]): a test that a
//! macro makes is judged by no rule.

pub mod based;
pub mod edited;
pub mod floor;
pub mod questions;
pub mod thrice;

pub use questions::SPARED;

use std::collections::BTreeMap;

use crate::changed::Change;
use crate::context::Context;
use crate::finding::{Exit, Finding, ToolFailure};
use crate::semantic::ask::{Answers, Asker, Question, Recall};
use crate::semantic::change::based::{Based, Head};
use crate::semantic::dismiss::{self, Dismissed};
use crate::semantic::perch::Answer;
use crate::semantic::rules::{FOLDER, Rule, whole};
use crate::semantic::{Judged, LINT, Mode, VARIABLE, report};
use crate::system::System;

/// The most units that one run puts to one rule.
pub const CAP: u32 = 400;

/// Holds one unit that fired under one rule of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fired {
    /// The index of the file's question.
    pub question: usize,
    /// The index of the rule among the question's.
    pub put: usize,
    /// The unit's answer.
    pub answer: Answer,
}

/// Holds, for each rule's id, what a run counted.
pub type Tallies = BTreeMap<String, report::Tally>;

/// Judges the change that `context` holds against its base.
#[must_use]
pub fn judge(context: &Context, system: &dyn System, mode: Mode) -> Judged {
    let read = whole::read(system, &context.root);
    let mut judged = Judged {
        findings: read.faults.clone(),
        failures: read.failures.clone(),
        ..Judged::default()
    };
    let Change::Known { base, from, paths } = context.against() else {
        return Judged::failed(ToolFailure::new(
            "xtask",
            "`semantic` asks about a change against its base, and the changed set is unknown.",
            "Run it in a git checkout of the repository.",
        ));
    };
    match edited::notes(system, &context.root, from, &read.rules, paths) {
        Ok(notes) => judged.notes.extend(notes),
        Err(failure) => judged.failures.push(failure),
    }
    judged.notes.extend(edited::cased(&read.cases, paths));
    if read.rules.is_empty() {
        judged.notes.push(format!(
            "no rule is in force: `{FOLDER}/` holds none, so nothing is asked."
        ));
        return finish(judged, mode);
    }
    let (questions, unasked) = questions::questions(context, system, &read.rules, paths);
    judged.findings.extend(unasked);
    judged.notes.push(format!(
        "the change against `{base}`, from `{from}`, holds {} path(s), and puts {} file(s) to a rule.",
        paths.len(),
        questions.len()
    ));
    if questions.is_empty() {
        return finish(judged, mode);
    }
    let asker = match Asker::new(context, system) {
        Ok(asker) => asker,
        Err(failure) => {
            judged.failures.push(failure);
            return finish(judged, mode);
        }
    };
    let head = asker.answer(&questions, Recall::Kept);
    let head = thrice::settle(&asker, &questions, &read.cases, head, &mut judged.notes);
    let mut tallies: Tallies = read
        .rules
        .iter()
        .map(|rule| (rule.id.clone(), report::Tally::default()))
        .collect();
    let fired = settled(&questions, &head, &mut tallies, &mut judged);
    judged.findings.extend(capped(&read.rules, &tallies));
    let based = Based {
        context,
        system,
        asker: &asker,
        cases: &read.cases,
        base,
        from,
    };
    based.split(&questions, &head, &fired, &mut tallies, &mut judged);
    judged.notes.extend(report::tallied(&tallies));
    finish(judged, mode)
}

/// Settles each question's answers against the dismissals of its file:
/// counts what was asked and what was dismissed, and returns the units that
/// fired at the head.
fn settled(
    questions: &[Question<'_>],
    head: &Answers,
    tallies: &mut Tallies,
    judged: &mut Judged,
) -> Head {
    let mut fired = Head {
        stand: Vec::new(),
        away: Vec::new(),
    };
    for (index, question) in questions.iter().enumerate() {
        let ruled = head.ruled.get(index).map_or(&[][..], Vec::as_slice);
        let Dismissed {
            stand,
            away,
            faults,
            idle,
        } = dismiss::settle(index, question, ruled);
        judged.notes.extend(idle);
        for (put, answers) in question.puts.iter().zip(ruled) {
            if let (Some(tally), Some(answers)) = (tallies.get_mut(&put.rule.id), answers) {
                tally.asked += answers.read;
                judged.notes.extend(floor::note(question, put, answers));
            }
        }
        for (dismissed, reason) in away {
            if let Some(put) = question.puts.get(dismissed.put) {
                count(tallies, put.rule, |tally| tally.dismissed += 1);
                let finding = report::finding(question, put.rule, &dismissed.answer);
                judged
                    .notes
                    .push(format!("dismissed, since \"{reason}\": {finding}"));
            }
            fired.away.push(dismissed);
        }
        fired.stand.extend(stand);
        judged.findings.extend(faults);
    }
    fired
}

/// Adds to the tally of `rule`.
pub(crate) fn count(tallies: &mut Tallies, rule: &Rule, add: impl FnOnce(&mut report::Tally)) {
    if let Some(tally) = tallies.get_mut(&rule.id) {
        add(tally);
    }
}

/// Settles what a run found: its findings sorted and without repeats,
/// whether one of them is the command's own, and the notes that say what
/// the mode and the far side's silence do to the run's exit.
fn finish(mut judged: Judged, mode: Mode) -> Judged {
    judged.findings.sort();
    judged.findings.dedup();
    judged.failures.sort();
    judged.failures.dedup();
    // A finding of the command's own is no model's answer: it fails the
    // run under either mode, whatever any rule's gate says.
    let own = |finding: &Finding| finding.lint == LINT;
    judged.faults = judged.findings.iter().any(own);
    if mode == Mode::Report && !judged.findings.iter().all(own) {
        judged.notes.push(format!(
            "`{VARIABLE}` is `{}`: what the model found is printed, and does not fail the run.",
            mode.name()
        ));
    }
    if let Some(why) = &judged.unanswered {
        // The note states an exit only where the run gives it.
        let open = if judged.exit(mode) == Exit::Unanswered {
            ", and nothing had fired: the run fails open, with exit 3"
        } else {
            ""
        };
        judged
            .notes
            .push(format!("the far side did not answer{open}. {why}"));
    }
    judged
}

/// Returns a finding for each rule that the run put to more than [`CAP`]
/// units.
fn capped(rules: &[Rule], tallies: &Tallies) -> Vec<Finding> {
    rules
        .iter()
        .filter_map(|rule| {
            let asked = tallies.get(&rule.id)?.asked;
            (asked > CAP).then(|| {
                Finding::new(
                    LINT,
                    &rule.file,
                    rule.line,
                    &format!(
                        "The rule `{}` was put to {asked} units in one run, and a rule reads {CAP} at most.",
                        rule.id
                    ),
                    "Narrow the rule's `where`, or give it an `except`, so that one change puts fewer units to it.",
                )
            })
        })
        .collect()
}
