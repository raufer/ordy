// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change is asked, and what each answer becomes.
//!
//! Every file that the change edited against its base, and that still
//! stands, is put to each rule that covers it, as it reads on disk. A unit
//! that fires is then one of three things:
//!
//! - dismissed, when a dismissal with a reason stands above it ([`dismiss`]);
//! - inherited, when the unit of the same name also fires on the file's text
//!   at the base: it is shown in a note and never fails the run;
//! - a finding, under the rule's id, otherwise: what the change brought.
//!
//! The command's own findings, of [`LINT`]: a fault of a rule file; a
//! dismissal with no reason, of a rule that does not fire there, or of no
//! rule that the file is put to; a rule's document that is not there; and a
//! rule that one run puts to more than [`CAP`] units. Each is a fault of
//! the tree that a machine knows, and fails the run under either mode.
//!
//! The far side's silence is exit `3` only while nothing has fired: once a
//! unit fires and its base cannot be asked, the run cannot say whether the
//! change brought it, and that is a failed tool.

use std::collections::BTreeMap;
use std::path::Path;

use crate::changed::{Change, Changed, git};
use crate::context::Context;
use crate::finding::{Finding, ToolFailure};
use crate::semantic::ask::{Answers, Asker, Lacking, Put, Question, Recall, document};
use crate::semantic::dismiss::{self, Dismissed};
use crate::semantic::perch::{self, Answer};
use crate::semantic::rules::{self, FOLDER, Rule};
use crate::semantic::{Judged, LINT, Mode, VARIABLE, report};
use crate::system::{Invocation, System};

/// The most units that one run puts to one rule.
pub const CAP: u32 = 400;

/// The folders whose files no rule is put to: the rules' own, and the
/// copies of other projects' files.
pub const SPARED: [&str; 2] = [".perch/", "upstream/"];

/// What this file reads from git, as a failure of git names it.
const READING: &str = "the base's text of a file";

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
    let read = rules::read(system, &context.root);
    let mut judged = Judged {
        findings: read.faults.clone(),
        ..Judged::default()
    };
    let Change::Known { base, from, paths } = context.against() else {
        return Judged::failed(ToolFailure::new(
            "xtask",
            "`semantic` asks about a change against its base, and the changed set is unknown.",
            "Run it in a git checkout of the repository.",
        ));
    };
    if read.rules.is_empty() {
        judged.notes.push(format!(
            "no rule is in force: `{FOLDER}/` holds none, so nothing is asked."
        ));
        return finish(judged, mode);
    }
    let (questions, lacking) = questions(context, system, &read.rules, paths);
    judged.findings.extend(lacking);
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
    let mut tallies: Tallies = read
        .rules
        .iter()
        .map(|rule| (rule.id.clone(), report::Tally::default()))
        .collect();
    let mut fired = Vec::new();
    for (index, question) in questions.iter().enumerate() {
        let ruled = head.ruled.get(index).map_or(&[][..], Vec::as_slice);
        let Dismissed {
            stand,
            away,
            faults,
        } = dismiss::settle(index, question, ruled);
        for (put, answers) in question.puts.iter().zip(ruled) {
            if let (Some(tally), Some(answers)) = (tallies.get_mut(&put.rule.id), answers) {
                tally.asked += answers.read;
            }
        }
        for (dismissed, reason) in away {
            if let Some(put) = question.puts.get(dismissed.put) {
                count(&mut tallies, put.rule, |tally| tally.dismissed += 1);
                let finding = report::finding(question, put.rule, &dismissed.answer);
                judged
                    .notes
                    .push(format!("dismissed, since \"{reason}\": {finding}"));
            }
        }
        fired.extend(stand);
        judged.findings.extend(faults);
    }
    judged.findings.extend(capped(&read.rules, &tallies));
    let based = Based {
        context,
        system,
        asker: &asker,
        base,
        from,
    };
    based.split(&questions, &head, fired, &mut tallies, &mut judged);
    judged.notes.extend(report::tallied(&tallies));
    finish(judged, mode)
}

/// Adds to the tally of `rule`.
fn count(tallies: &mut Tallies, rule: &Rule, add: impl FnOnce(&mut report::Tally)) {
    if let Some(tally) = tallies.get_mut(&rule.id) {
        add(tally);
    }
}

/// Settles what a run found: its findings sorted and without repeats,
/// whether one of them is the command's own, and the note that says what
/// the mode does to the rest.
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
        judged.notes.push(format!(
            "the far side did not answer, and nothing had fired: the run fails open, with exit 3. {why}"
        ));
    }
    judged
}

/// Returns the questions of the change: each path that it edited and did
/// not delete, outside [`SPARED`], with the rules that cover it; and a
/// finding for each rule whose document is named and is not there.
fn questions<'r>(
    context: &Context,
    system: &dyn System,
    rules: &'r [Rule],
    paths: &[Changed],
) -> (Vec<Question<'r>>, Vec<Finding>) {
    let mut questions = Vec::new();
    let mut lacking = Vec::new();
    for changed in paths {
        let path = &changed.path;
        if changed.deleted || SPARED.iter().any(|spared| path.starts_with(spared)) {
            continue;
        }
        let mut puts = Vec::new();
        for rule in rules.iter().filter(|rule| rule.covers(path)) {
            match document(system, &context.root, rule, path) {
                Ok(document) => puts.push(Put { rule, document }),
                Err(Lacking::Nearest) => {}
                Err(Lacking::Named(named)) => lacking.push(Finding::new(
                    LINT,
                    &rule.file,
                    rule.line,
                    &format!(
                        "The rule `{}` sends the document `{named}` with each unit, and no such file is in the tree.",
                        rule.id
                    ),
                    "Set the rule's `context` to a path from the root that is there, or to a file's name.",
                )),
            }
        }
        // A file that does not read as text is put to no rule.
        if let (false, Ok(text)) = (puts.is_empty(), system.read(&context.root.join(path))) {
            questions.push(Question {
                path: path.clone(),
                text,
                puts,
            });
        }
    }
    (questions, lacking)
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

/// Holds what the base's text is asked with.
struct Based<'a> {
    context: &'a Context,
    system: &'a dyn System,
    asker: &'a Asker<'a>,
    base: &'a str,
    from: &'a str,
}

impl Based<'_> {
    /// Splits the units that fired into the inherited and the findings, by
    /// asking the base's text of each file under the rules that fired
    /// there; and says what the far side's silence becomes.
    fn split(
        &self,
        questions: &[Question<'_>],
        head: &Answers,
        fired: Vec<Fired>,
        tallies: &mut Tallies,
        judged: &mut Judged,
    ) {
        let mut notes = vec![report::asked(head)];
        judged.failures.extend(head.failures.iter().cloned());
        let silent = head.unanswered.clone();
        if fired.is_empty() || silent.is_some() || !head.failures.is_empty() {
            match silent {
                Some(why) if fired.is_empty() => judged.unanswered = Some(why),
                Some(why) => judged.failures.push(unsplit(fired.len(), &why)),
                None => {}
            }
            judged.notes.extend(notes);
            return;
        }
        let (at_base, indexes) = match self.at_base(questions, &fired) {
            Ok(asked) => asked,
            Err(failure) => {
                judged.notes.extend(notes);
                judged.failures.push(failure);
                return;
            }
        };
        let base = self.asker.answer(&at_base, Recall::Kept);
        notes.push(format!("at the base, {}", report::asked(&base)));
        judged.notes.extend(notes);
        judged.failures.extend(base.failures.iter().cloned());
        if let Some(why) = &base.unanswered {
            judged.failures.push(unsplit(fired.len(), why));
        }
        if base.unanswered.is_some() || !base.failures.is_empty() {
            return;
        }
        for one in fired {
            let (Some(question), Some(put)) = (
                questions.get(one.question),
                questions
                    .get(one.question)
                    .and_then(|q| q.puts.get(one.put)),
            ) else {
                continue;
            };
            let was = indexes
                .iter()
                .position(|index| *index == one.question)
                .and_then(|at| Some((at_base.get(at)?, base.ruled.get(at)?)));
            let inherited = was.is_some_and(|(asked, ruled)| {
                asked.puts.iter().zip(ruled).any(|(base_put, answers)| {
                    base_put.rule.id == put.rule.id
                        && answers
                            .iter()
                            .flat_map(|ruled| &ruled.answers)
                            .any(|answer| {
                                answer.unit == one.answer.unit
                                    && report::fires(base_put.rule, answer)
                            })
                })
            });
            let finding = report::finding(question, put.rule, &one.answer);
            if inherited {
                count(tallies, put.rule, |tally| tally.inherited += 1);
                judged
                    .notes
                    .push(format!("inherited from `{}`: {finding}", self.base));
            } else {
                count(tallies, put.rule, |tally| tally.broken += 1);
                judged.gates |= put.rule.gates;
                judged.findings.push(finding);
            }
        }
    }

    /// Returns a question for the base's text of each file where a unit
    /// fired, under the rules that fired there, with the index of the
    /// file's own question beside it. A file that the base does not hold
    /// has none.
    fn at_base<'r>(
        &self,
        questions: &[Question<'r>],
        fired: &[Fired],
    ) -> Result<(Vec<Question<'r>>, Vec<usize>), ToolFailure> {
        let root = &self.context.root;
        let commit = format!("{}^{{commit}}", self.from);
        let named = self.system.run(&Invocation::new(
            "git",
            &["rev-parse", "--verify", "--quiet", &commit],
            root,
        ));
        if !named.is_ok_and(|output| output.succeeded()) {
            return Ok((Vec::new(), Vec::new()));
        }
        let mut asked = Vec::new();
        let mut indexes = Vec::new();
        for (index, question) in questions.iter().enumerate() {
            let puts: Vec<Put<'r>> = question
                .puts
                .iter()
                .enumerate()
                .filter(|(put, _)| {
                    fired
                        .iter()
                        .any(|one| one.question == index && one.put == *put)
                })
                .map(|(_, put)| put.clone())
                .collect();
            if puts.is_empty() || !self.holds(root, &question.path)? {
                continue;
            }
            let shown = format!("{}:./{}", self.from, question.path);
            let text = git(self.system, root, &["show", &shown], READING)?.stdout;
            indexes.push(index);
            asked.push(Question {
                path: question.path.clone(),
                text,
                puts,
            });
        }
        Ok((asked, indexes))
    }

    /// Whether the base holds a file at `path`.
    fn holds(&self, root: &Path, path: &str) -> Result<bool, ToolFailure> {
        let listed = git(
            self.system,
            root,
            &["ls-tree", "-z", "--name-only", self.from, "--", path],
            READING,
        )?;
        Ok(listed.stdout.split('\0').any(|name| name == path))
    }
}

/// The failure of a run that cannot say which of the units that fired the
/// change brought.
fn unsplit(fired: usize, why: &str) -> ToolFailure {
    ToolFailure::new(
        perch::TOOL,
        &format!(
            "The far side stopped answering after {fired} unit(s) fired, so the run cannot say which of them the change brought. {why}"
        ),
        "Run the command again: each answer already given is kept, and only the rest is asked.",
    )
}
