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
//! case's line, and never a pass: a case whose rule has no document for the
//! target, and one whose target names no unit that the rule gave an answer
//! for. A case that names what is not there is told before anything is
//! asked ([`held`](cases::held)), and is not asked.
//!
//! A rule of whole files that sends a document and has no case, such as
//! one over a part's language, is asked three times of every tracked file
//! and every planted text it covers, and a file is judged to fire when two
//! of the three answers fire. Of a file of the tree nothing is expected, so
//! its answers are a note. A text planted where such a rule reaches is the
//! rule's offender: one that is judged quiet is a finding under the rule's
//! id, at the planted text's line, as a labelled case that answers
//! otherwise is. A rule with no case and no offender is measured by
//! nothing, and is a finding of [`LINT`].

use std::collections::BTreeMap;

use crate::changed::git;
use crate::context::Context;
use crate::finding::{Exit, Finding};
use crate::semantic::ask::{Answers, Asker, Put, Question, Recall, document};
use crate::semantic::cases::held::thrice;
use crate::semantic::cases::{self, Case, Expect, Planted};
use crate::semantic::change::SPARED;
use crate::semantic::perch::{Ruled, percent};
use crate::semantic::report::{self, fires};
use crate::semantic::rules::whole::{self, Whole};
use crate::semantic::rules::{FOLDER, Rule};
use crate::semantic::{Judged, LINT, Mode};
use crate::system::System;

/// How many times a rule with no case is asked of each file.
pub const TIMES: usize = 3;

/// How many of those answers must fire for the file to be judged to fire.
pub const QUORUM: usize = 2;

/// What to do about a planted offender that the model judges quiet.
const OFFEND: &str = "Reword the rule's `ensure` until its offender fires, or plant a text that breaks the rule; the floor is never moved to pass, and no planted text is removed for its answer.";

/// What to do about a case that the model answers otherwise than expected.
const REWORD: &str = "Reword the rule's `ensure` until the case answers as expected, or correct the case's `expect` and its `why`; the floor is never raised to pass a case, and no case is removed for its answer.";

/// Runs every rule over its cases, and each rule of whole files that sends
/// a document and has none over the files it covers.
#[must_use]
pub fn run(context: &Context, system: &dyn System) -> Judged {
    let whole = whole::read(system, &context.root);
    let mut judged = Judged {
        findings: whole.faults.clone(),
        failures: whole.failures.clone(),
        ..Judged::default()
    };
    if whole.rules.is_empty() {
        judged.notes.push(format!(
            "no rule is in force: `{FOLDER}/` holds none, so nothing is asked."
        ));
    } else {
        judged.findings.extend(unmeasured(&whole));
        match Asker::new(context, system) {
            Err(failure) => judged.failures.push(failure),
            Ok(asker) => {
                let measure = Measure {
                    context,
                    system,
                    asker: &asker,
                    whole: &whole,
                };
                measure.labelled(&mut judged);
                if judged.unanswered.is_none() && judged.failures.is_empty() {
                    measure.unlabelled(&mut judged);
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

/// Returns a finding for each rule that nothing measures: one that no case
/// names, and that is not asked three times of an offender planted where it
/// reaches.
fn unmeasured(whole: &Whole) -> Vec<Finding> {
    let uncased = |rule: &&Rule| whole.cases.iter().all(|case| case.rule != rule.id);
    let planted = |rule: &Rule| whole.planted.iter().any(|text| rule.covers(&text.path));
    (whole.rules.iter().filter(uncased))
        .filter(|rule| !(thrice(rule, &whole.cases) && planted(rule)))
        .map(|rule| {
            let (lacks, fix) = if thrice(rule, &whole.cases) {
                (
                    "has no labelled case, and no planted text stands where it reaches, so nothing measures that it fires",
                    format!("Plant an offender of the rule in `{}`, at a path that the rule covers.", cases::PATH),
                )
            } else {
                (
                    "has no labelled case",
                    format!("Add a case that must fire and exemplars that must stay quiet to `{}`.", cases::PATH),
                )
            };
            let message = format!("The rule `{}` {lacks}.", rule.id);
            Finding::new(LINT, &rule.file, rule.line, &message, &fix)
        })
        .collect()
}

/// Holds what a measurement asks with.
struct Measure<'a> {
    context: &'a Context,
    system: &'a dyn System,
    asker: &'a Asker<'a>,
    whole: &'a Whole,
}

impl<'a> Measure<'a> {
    /// The question of the file at `path` under `rules`, each with its
    /// document: of the text planted at that path, else of the file of the
    /// tree. `None` when neither reads, when the file of the tree is a
    /// link, which is never read through, or when no rule has its document
    /// there.
    fn question(&self, path: &str, rules: &[&'a Rule]) -> Option<Question<'a>> {
        let planted = self.planted(path);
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

    /// The text planted at `path`, when one is.
    fn planted(&self, path: &str) -> Option<&'a Planted> {
        let planted = &self.whole.planted;
        planted.iter().find(|planted| planted.path == path)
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
        self.whole.rules.iter().find(|rule| rule.id == case.rule)
    }

    /// Asks each labelled case that can be asked, one scan for each file,
    /// and says how each answered.
    fn labelled(&self, judged: &mut Judged) {
        let listed = &self.whole.askable;
        let mut by_path: BTreeMap<&str, Vec<&'a Rule>> = BTreeMap::new();
        for case in listed {
            let rules = by_path.entry(case.path.as_str()).or_default();
            if let Some(rule) = self.rule_of(case)
                && !rules.iter().any(|other| other.id == rule.id)
            {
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
            let put = at.and_then(|at| {
                let puts = &questions.get(at)?.puts;
                let put = puts.iter().position(|put| put.rule.id == rule.id)?;
                Some(answers.ruled.get(at)?.get(put)?.as_ref())
            });
            match put {
                Some(Some(ruled)) => measured(case, rule, ruled, judged),
                // A scan that gave no answer has said so: the run is not whole.
                Some(None) => {}
                None => judged.findings.push(case.fault(&format!(
                    "The rule `{}` has no document for `{}`, so the case cannot be asked.",
                    case.rule, case.path
                ))),
            }
        }
    }

    /// Asks each rule of whole files that sends a document and has no
    /// case, [`TIMES`] times, of every tracked file and planted text it
    /// covers.
    fn unlabelled(&self, judged: &mut Judged) {
        let bare: Vec<&'a Rule> = (self.whole.rules.iter())
            .filter(|rule| thrice(rule, &self.whole.cases))
            .collect();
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
        let planted = self.whole.planted.iter().map(|text| text.path.as_str());
        let questions: Vec<Question<'a>> = tracked
            .split('\0')
            .chain(planted)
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
        for (at, question) in questions.iter().enumerate() {
            for (put, asked) in question.puts.iter().enumerate() {
                let sure = answers_of(&rounds, at, put);
                let past = sure.iter().filter(|sure| **sure > asked.rule.floor * 100);
                let fires = past.count() >= QUORUM;
                let shown: Vec<String> = (sure.iter())
                    .map(|sure| format!("{}%", percent(*sure)))
                    .collect();
                let shown = shown.join(", ");
                let (id, floor) = (&asked.rule.id, asked.rule.floor);
                judged.notes.push(format!(
                    "`{id}` `{}`: {shown} against a floor of {floor}%: {}.",
                    question.path,
                    if fires { "fires" } else { "quiet" }
                ));
                if let (false, Some(planted)) = (fires, self.planted(&question.path)) {
                    let message = format!(
                        "The text planted at `{}` is the offender of the rule `{id}`, which has no labelled case, and the model is {shown} sure that it breaks the rule, whose floor is {floor}%: fewer than {QUORUM} of the {TIMES} answers fire.",
                        question.path
                    );
                    let finding = Finding::new(id, cases::PATH, planted.line, &message, OFFEND);
                    judged.findings.push(finding);
                }
            }
        }
    }
}

/// Says how one labelled case answered: a note where it is as expected, a
/// finding where it is not, or where the rule gave no answer for the case's
/// target, which is then not measured.
fn measured(case: &Case, rule: &Rule, ruled: &Ruled, judged: &mut Judged) {
    // A case is asked only when its target fits its rule.
    let answer = match &case.unit {
        None => ruled.answers.first(),
        Some(unit) => ruled.answers.iter().find(|answer| answer.unit == *unit),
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

/// Returns the answers of the `rounds`, in order, for the rule at `put` of
/// the question at `at`: how sure the model is of the file, and zero where
/// perch lists none.
fn answers_of(rounds: &[Answers], at: usize, put: usize) -> Vec<u32> {
    rounds
        .iter()
        .map(|round| {
            let ruled = round.ruled.get(at).and_then(|ruled| ruled.get(put));
            let answers = ruled.and_then(Option::as_ref).map(|ruled| &ruled.answers);
            let first = answers.and_then(|answers| answers.first());
            first.map_or(0, |answer| answer.sure)
        })
        .collect()
}
