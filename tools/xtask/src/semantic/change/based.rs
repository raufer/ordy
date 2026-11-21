// SPDX-License-Identifier: MIT OR Apache-2.0
//! Splits the units that fired into what the change inherited and what it
//! brought, by asking the base's text of each file under the rules that
//! fired there.
//!
//! perch names a unit by its bare name, without the `mod` or the class
//! around it, so two units of one file may share a name. At most as many
//! units of a name are inherited as fire at the base: each dismissed unit
//! of the name is counted against that number first, wherever it stands,
//! and then the others in the order they stand in the file; the rest are
//! the change's own. A unit's full identity comes with the reader of
//! syntax.
//!
//! A rule that is asked three times of a file at the head is asked three
//! times of the file's text at the base too ([`thrice`]).
//!
//! The far side's silence is exit `3` only while nothing has fired: once a
//! unit fires and its base cannot be asked, the run cannot say whether the
//! change brought it, and that is a failed tool.

use std::path::Path;

use crate::changed::git;
use crate::context::Context;
use crate::finding::ToolFailure;
use crate::semantic::Judged;
use crate::semantic::ask::{Answers, Asker, Put, Question, Recall};
use crate::semantic::cases::Case;
use crate::semantic::change::{Fired, Tallies, count, thrice};
use crate::semantic::perch::{self, Answer, Ruled};
use crate::semantic::report;
use crate::system::{Invocation, System};

/// What this file reads from git, as a failure of git names it.
const READING: &str = "the base's text of a file";

/// Holds what the base's text is asked with.
pub struct Based<'a> {
    /// The run's context.
    pub context: &'a Context,
    /// The machine.
    pub system: &'a dyn System,
    /// What the run asks with.
    pub asker: &'a Asker<'a>,
    /// Every labelled case: a rule that none names may be asked more than
    /// once of a file.
    pub cases: &'a [Case],
    /// The base, as the change names it.
    pub base: &'a str,
    /// The commit that the change is read from.
    pub from: &'a str,
}

/// Holds the units that fired at the head, by what became of each.
pub struct Head {
    /// The units that fired and that nothing dismisses.
    pub stand: Vec<Fired>,
    /// The units that a dismissal took away.
    pub away: Vec<Fired>,
}

/// Returns whether `from`, the commit that a change is read from, is in
/// the repository at `root`: a change against no commit has no base to ask.
#[must_use]
pub fn exists(system: &dyn System, root: &Path, from: &str) -> bool {
    let commit = format!("{from}^{{commit}}");
    let named = system.run(&Invocation::new(
        "git",
        &["rev-parse", "--verify", "--quiet", &commit],
        root,
    ));
    named.is_ok_and(|output| output.succeeded())
}

impl Based<'_> {
    /// Splits the units that fired into the inherited and the findings, and
    /// says what the far side's silence becomes.
    pub fn split(
        &self,
        questions: &[Question<'_>],
        head: &Answers,
        fired: &Head,
        tallies: &mut Tallies,
        judged: &mut Judged,
    ) {
        let mut notes = vec![report::asked(head)];
        judged.failures.extend(head.failures.iter().cloned());
        let silent = head.unanswered.clone();
        let stand = &fired.stand;
        // A unit that fired in a scan left unwhole is in no answer, and
        // still ends the fail-open: the run saw it fire.
        let seen = stand.len() + usize::try_from(head.fired_in_part).unwrap_or(usize::MAX);
        if stand.is_empty() || silent.is_some() || !head.failures.is_empty() {
            match silent {
                Some(why) if seen == 0 => judged.unanswered = Some(why),
                Some(why) => judged.failures.push(unsplit(seen, &why)),
                None => {}
            }
            judged.notes.extend(notes);
            return;
        }
        let (at_base, indexes) = match self.at_base(questions, stand) {
            Ok(asked) => asked,
            Err(failure) => {
                judged.notes.extend(notes);
                judged.failures.push(failure);
                return;
            }
        };
        let base = self.asker.answer(&at_base, Recall::Kept);
        // The base is judged as the head was; its answers have no note.
        let base = thrice::settle(self.asker, &at_base, self.cases, base, &mut Vec::new());
        notes.push(format!("at the base, {}", report::asked(&base)));
        judged.notes.extend(notes);
        judged.failures.extend(base.failures.iter().cloned());
        if let Some(why) = &base.unanswered {
            judged.failures.push(unsplit(seen, why));
        }
        if base.unanswered.is_some() || !base.failures.is_empty() {
            return;
        }
        for one in stand {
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
            let at_base = was.map_or(0, |(asked, ruled)| fire(asked, ruled, put, &one.answer));
            // How many units of this name the base's count is spent on
            // before this one: each that a dismissal took, wherever it
            // stands, and each that fires above this one in the file.
            let named = |other: &&Fired| {
                other.question == one.question
                    && other.put == one.put
                    && other.answer.unit == one.answer.unit
            };
            let above = |other: &&Fired| other.answer.line < one.answer.line;
            let ahead = fired.away.iter().filter(named).count()
                + stand.iter().filter(named).filter(above).count();
            let finding = report::finding(question, put.rule, &one.answer);
            if ahead < at_base {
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
        if !exists(self.system, root, self.from) {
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

/// How many units of the name of `unit` fire at the base under the rule of
/// `put`: `asked` is the base's question, and `ruled` its answers.
fn fire(asked: &Question<'_>, ruled: &[Option<Ruled>], put: &Put<'_>, unit: &Answer) -> usize {
    asked
        .puts
        .iter()
        .zip(ruled)
        .filter(|(base_put, _)| base_put.rule.id == put.rule.id)
        .flat_map(|(base_put, answers)| {
            let answers = answers.iter().flat_map(|ruled| &ruled.answers);
            answers
                .filter(|answer| answer.unit == unit.unit && report::fires(base_put.rule, answer))
        })
        .count()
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
