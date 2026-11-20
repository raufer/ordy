// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask semantic --calibrate`: each rule over its labelled cases.
//!
//! A case is one item of [`cases::PATH`]: a rule, a target, whether the
//! rule should fire there or stay quiet, and why. The run asks each case
//! afresh and prints, for each, what was expected and how sure the model
//! is. A case that answers otherwise is a finding under its rule's id, at
//! the case's line, and exit `1` whatever the mode: the disagreement is the
//! measurement, and a case is never dropped for it. A case is asked of its
//! target wherever the rule's `where` reaches.
//!
//! A case that the run could not measure is a finding of [`LINT`] at the
//! case's line, and never a pass: a case of a rule that could not be put
//! to the target, and a case whose target names no unit that the rule gave
//! an answer for.
//!
//! A rule of whole files that sends a document and has no case, such as
//! one over a hub's language, is asked three times of every tracked file
//! and every planted text it covers, and a file is judged to fire when two
//! of the three answers fire. Nothing is expected of those answers, so they
//! are notes and no findings. Any other rule with no case is a finding of
//! [`LINT`].

use std::collections::BTreeMap;

use crate::changed::git;
use crate::context::Context;
use crate::finding::{Exit, Finding};
use crate::semantic::ask::{Answers, Asker, Put, Question, Recall, document};
use crate::semantic::cases::{self, Case, Expect, Planted};
use crate::semantic::change::SPARED;
use crate::semantic::perch::{Ruled, percent};
use crate::semantic::report::{self, fires};
use crate::semantic::rules::{self, Each, FOLDER, Rule};
use crate::semantic::{Judged, LINT, Mode};
use crate::system::System;

/// How many times a rule with no case is asked of each file.
pub const TIMES: usize = 3;

/// How many of those answers must fire for the file to be judged to fire.
pub const QUORUM: usize = 2;

/// What to do about a case that the model answers otherwise than expected.
const REWORD: &str = "Reword the rule's `ensure` until the case answers as expected, or correct the case's `expect` and its `why`; the floor is never raised to pass a case, and no case is removed for its answer.";

/// Runs every rule over its cases, and each rule of whole files that sends
/// a document and has none over the files it covers.
#[must_use]
pub fn run(context: &Context, system: &dyn System) -> Judged {
    let read = rules::read(system, &context.root);
    let text = system
        .read(&context.root.join(cases::PATH))
        .unwrap_or_default();
    let listed = cases::parse(&text);
    let mut judged = Judged {
        findings: read.faults.iter().chain(&listed.faults).cloned().collect(),
        ..Judged::default()
    };
    if read.rules.is_empty() {
        judged.notes.push(format!(
            "no rule is in force: `{FOLDER}/` holds none, so nothing is asked."
        ));
    } else {
        match Asker::new(context, system) {
            Err(failure) => judged.failures.push(failure),
            Ok(asker) => {
                let measure = Measure {
                    context,
                    system,
                    asker: &asker,
                    rules: &read.rules,
                    planted: &listed.planted,
                };
                measure.labelled(&listed.cases, &mut judged);
                if judged.unanswered.is_none() && judged.failures.is_empty() {
                    measure.unlabelled(&listed.cases, &mut judged);
                }
            }
        }
    }
    judged.faults = !judged.findings.is_empty();
    judged.findings.sort();
    judged.findings.dedup();
    if let Some(why) = &judged.unanswered {
        // The note states an exit only where the run gives it.
        let open = if judged.exit(Mode::Report) == Exit::Unanswered {
            ", and the run ends with exit 3"
        } else {
            ""
        };
        judged.notes.push(format!(
            "the far side did not answer: the measurement is not whole{open}. {why}"
        ));
    }
    judged
}

/// Holds what a measurement asks with.
struct Measure<'a> {
    context: &'a Context,
    system: &'a dyn System,
    asker: &'a Asker<'a>,
    rules: &'a [Rule],
    planted: &'a [Planted],
}

impl<'a> Measure<'a> {
    /// The question of the file at `path` under `rules`, each with its
    /// document: of the text planted at that path, else of the file of the
    /// tree. `None` when neither reads, when the file of the tree is a
    /// link, which is never read through, or when no rule has its document
    /// there.
    fn question(&self, path: &str, rules: &[&'a Rule]) -> Option<Question<'a>> {
        let planted = self.planted.iter().find(|planted| planted.path == path);
        let file = self.context.root.join(path);
        let text = match planted {
            Some(planted) => planted.text.clone(),
            None if self.system.is_link(&file) => return None,
            None => self.system.read(&file).ok()?,
        };
        let puts: Vec<Put<'a>> = rules
            .iter()
            .filter_map(|rule| {
                let document = document(self.system, &self.context.root, rule, path).ok()?;
                Some(Put { rule, document })
            })
            .collect();
        (!puts.is_empty()).then(|| Question {
            path: path.to_owned(),
            text,
            puts,
        })
    }

    /// Moves what a round cost and how it failed into `judged`.
    fn spent(answers: &Answers, judged: &mut Judged) {
        judged.notes.push(report::asked(answers));
        judged.failures.extend(answers.failures.iter().cloned());
        if judged.unanswered.is_none() {
            judged.unanswered.clone_from(&answers.unanswered);
        }
    }

    /// The rule that `case` names.
    fn rule_of(&self, case: &Case) -> Option<&'a Rule> {
        self.rules.iter().find(|rule| rule.id == case.rule)
    }

    /// Asks each labelled case, one scan for each file, and says how each
    /// answered.
    fn labelled(&self, listed: &[Case], judged: &mut Judged) {
        let mut by_path: BTreeMap<&str, Vec<&'a Rule>> = BTreeMap::new();
        for case in listed {
            let Some(rule) = self.rule_of(case) else {
                judged.findings.push(case.fault(&format!(
                    "The case names the rule `{}`, which `{FOLDER}/` does not hold.",
                    case.rule
                )));
                continue;
            };
            let rules = by_path.entry(case.path.as_str()).or_default();
            if !rules.iter().any(|other| other.id == rule.id) {
                rules.push(rule);
            }
        }
        let questions: Vec<Question<'a>> = by_path
            .iter()
            .filter_map(|(path, rules)| self.question(path, rules))
            .collect();
        // With no question to ask, each case is still told why it has none.
        let answers = if questions.is_empty() {
            Answers::default()
        } else {
            let answers = self.asker.answer(&questions, Recall::Fresh);
            Self::spent(&answers, judged);
            answers
        };
        for case in listed {
            let Some(rule) = self.rule_of(case) else {
                continue;
            };
            let at = questions
                .iter()
                .position(|question| question.path == case.path);
            let Some((question, ruled)) =
                at.and_then(|at| Some((questions.get(at)?, answers.ruled.get(at)?)))
            else {
                judged.findings.push(case.fault(&format!(
                    "The case's file, `{}`, is a link or does not read as text, or the rule `{}` has no document there.",
                    case.path, case.rule
                )));
                continue;
            };
            let put = question.puts.iter().position(|put| put.rule.id == rule.id);
            match put.map(|put| ruled.get(put)) {
                Some(Some(Some(ruled))) => measured(case, rule, ruled, judged),
                // A scan that gave no answer has said so: the run is not whole.
                Some(_) => {}
                None => judged.findings.push(case.fault(&format!(
                    "The rule `{}` has no document for `{}`, so the case cannot be asked.",
                    case.rule, case.path
                ))),
            }
        }
    }

    /// Asks each rule of whole files that sends a document and has no
    /// case, [`TIMES`] times, of every tracked file and planted text it
    /// covers; any other rule with no case is a finding.
    fn unlabelled(&self, listed: &[Case], judged: &mut Judged) {
        let uncased = |rule: &Rule| listed.iter().all(|case| case.rule != rule.id);
        let hubs = |rule: &Rule| rule.context.is_some() && rule.each == Each::File;
        let (bare, lone): (Vec<&'a Rule>, Vec<&'a Rule>) = self
            .rules
            .iter()
            .filter(|rule| uncased(rule))
            .partition(|rule| hubs(rule));
        for rule in lone {
            judged.findings.push(Finding::new(
                LINT,
                &rule.file,
                rule.line,
                &format!("The rule `{}` has no labelled case.", rule.id),
                &format!(
                    "Add a case that must fire and exemplars that must stay quiet to `{}`.",
                    cases::PATH
                ),
            ));
        }
        if bare.is_empty() {
            return;
        }
        let root = &self.context.root;
        let tracked = match git(self.system, root, &["ls-files", "-z"], "the tracked files") {
            Ok(output) => output.stdout,
            Err(failure) => {
                judged.failures.push(failure);
                return;
            }
        };
        let spared = |path: &str| SPARED.iter().any(|spared| path.starts_with(spared));
        let questions: Vec<Question<'a>> = tracked
            .split('\0')
            .chain(self.planted.iter().map(|planted| planted.path.as_str()))
            .filter(|path| !path.is_empty() && !spared(path))
            .filter_map(|path| {
                let covering: Vec<&'a Rule> = bare
                    .iter()
                    .copied()
                    .filter(|rule| rule.covers(path))
                    .collect();
                self.question(path, &covering)
            })
            .collect();
        let mut rounds = Vec::new();
        for _ in 0..TIMES {
            let answers = self.asker.answer(&questions, Recall::Fresh);
            Self::spent(&answers, judged);
            if answers.unanswered.is_some() || !answers.failures.is_empty() {
                return;
            }
            rounds.push(answers);
        }
        judged.notes.extend(thrice(&questions, &rounds));
    }
}

/// Says how one labelled case answered: a note where it is as expected, a
/// finding where it is not, or where the rule gave no answer for the case's
/// target, which is then not measured.
fn measured(case: &Case, rule: &Rule, ruled: &Ruled, judged: &mut Judged) {
    let answer = match (rule.each, &case.unit) {
        (Each::File, None) => ruled.answers.first(),
        (Each::Method | Each::Test, Some(unit)) => {
            ruled.answers.iter().find(|answer| answer.unit == *unit)
        }
        (Each::File, Some(_)) => {
            judged.findings.push(case.fault(&format!(
                "The case's target names a unit, and the rule `{}` is asked of whole files.",
                case.rule
            )));
            return;
        }
        (Each::Method | Each::Test, None) => {
            judged.findings.push(case.fault(&format!(
                "The case's target names no unit, and the rule `{}` is asked of each {}: the target is `<file>::<unit>`.",
                case.rule,
                rule.each.word()
            )));
            return;
        }
    };
    let Some(answer) = answer else {
        judged.findings.push(case.fault(&format!(
            "The rule `{}` gave no answer for `{}`, so the case is not measured: perch read {} unit(s) of `{}`, and listed {}.",
            case.rule,
            case.target(),
            ruled.read,
            case.path,
            ruled.answers.len()
        )));
        return;
    };
    let got = percent(answer.sure);
    let fired = fires(rule, answer);
    let wanted = case.expect.verb();
    if fired == (case.expect == Expect::Fire) {
        judged.notes.push(format!(
            "`{}` `{}`: expected {wanted}, got {got}% against a floor of {}%: as expected.",
            rule.id,
            case.target(),
            rule.floor
        ));
    } else {
        judged.findings.push(Finding::new(
            &rule.id,
            cases::PATH,
            case.line,
            &format!(
                "The case `{}` is expected to {wanted}, and the model is {got}% sure that it breaks the rule, whose floor is {}%.",
                case.target(),
                rule.floor
            ),
            REWORD,
        ));
    }
}

/// Returns one note for each file and rule of `questions`: the answers of
/// the `rounds`, in order, and whether [`QUORUM`] of them fire.
fn thrice(questions: &[Question<'_>], rounds: &[Answers]) -> Vec<String> {
    let mut notes = Vec::new();
    for (at, question) in questions.iter().enumerate() {
        for (put, asked) in question.puts.iter().enumerate() {
            let sure: Vec<u32> = rounds
                .iter()
                .map(|round| {
                    let ruled = round.ruled.get(at).and_then(|ruled| ruled.get(put));
                    let answers = ruled.and_then(Option::as_ref).map(|ruled| &ruled.answers);
                    let first = answers.and_then(|answers| answers.first());
                    first.map_or(0, |answer| answer.sure)
                })
                .collect();
            let fired = sure
                .iter()
                .filter(|sure| **sure > asked.rule.floor * 100)
                .count();
            let shown: Vec<String> = sure
                .iter()
                .map(|sure| format!("{}%", percent(*sure)))
                .collect();
            notes.push(format!(
                "`{}` `{}`: {} against a floor of {}%: {}.",
                asked.rule.id,
                question.path,
                shown.join(", "),
                asked.rule.floor,
                if fired >= QUORUM { "fires" } else { "quiet" }
            ));
        }
    }
    notes
}
