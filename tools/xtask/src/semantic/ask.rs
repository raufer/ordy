// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts files to their rules: recalls each answer that is kept, scans the
//! rest, a few files at once, and keeps what perch answers. Before the
//! first scan that a run owes, perch is installed from its lock
//! ([`super::install`]); a run that owes none installs nothing.
//!
//! One file is one scan, in a view of its own, so that what a unit is
//! shown never depends on which other files a run asks. A rule that sees
//! its unit's whole file (`sees: file`) is asked again each time. Once a
//! scan finds the far side silent, or perch failing, no further scan
//! starts: each would wait on the same outage.
//!
//! A file that a rule covers is read, or the run fails: a file that perch
//! would leave out in silence is a failed tool before anything is asked
//! ([`unread`]), and so is a rule of whole files that read nothing of its
//! file.

pub mod document;

pub use document::{Lacking, document};

use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;

use crate::context::Context;
use crate::finding::ToolFailure;
use crate::semantic::answers::{Kept, digest};
use crate::semantic::install::{self, Installed};
use crate::semantic::package::Files;
use crate::semantic::perch::{self, Asked, Ruled, skips};
use crate::semantic::report::fires;
use crate::semantic::rules::files::SETTINGS;
use crate::semantic::rules::{Each, Rule};
use crate::semantic::view::{self, ATTRIBUTES, View};
use crate::system::System;

/// The variable that names the endpoint perch asks; part of an answer's key.
pub const ENDPOINT: &str = "PERCH_BASE_URL";

/// The variable that names the model perch asks; part of an answer's key.
pub const MODEL: &str = "PERCH_MODEL_ID";

/// How many files are scanned at once.
const AT_ONCE: usize = 6;

/// Holds one rule that a file is put to, with the document sent beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Put<'r> {
    /// The rule.
    pub rule: &'r Rule,
    /// The rule's document for this file: its path from the root, and its
    /// text.
    pub document: Option<(String, String)>,
}

/// Holds one file and the rules it is put to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question<'r> {
    /// The file's path, from the repository's root.
    pub path: String,
    /// The text that is asked about.
    pub text: String,
    /// The rules, each with its document.
    pub puts: Vec<Put<'r>>,
}

/// Names whether a kept answer may stand for a scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recall {
    /// A kept answer is used.
    Kept,
    /// A kept answer is used, under the key of this further asking of the
    /// same question: a rule that is asked more than once of a file keeps
    /// each of its answers.
    Again(u8),
    /// Everything is asked, and nothing is kept: a measurement.
    Fresh,
}

/// Holds what a round of questions gave.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answers {
    /// For each question, the answer of each of its rules, in their order;
    /// `None` for a rule that was not answered.
    pub ruled: Vec<Vec<Option<Ruled>>>,
    /// The scans that perch answered.
    pub scans: u32,
    /// The answers that were recalled.
    pub recalled: u32,
    /// The requests that perch sent.
    pub requests: u64,
    /// What they cost, in dollars.
    pub cost: f64,
    /// Why the far side did not answer, when it did not.
    pub unanswered: Option<String>,
    /// The units that fired in a scan that the far side then left unwhole:
    /// they are in no answer, and a run that holds one never fails open.
    pub fired_in_part: u32,
    /// Every tool that failed.
    pub failures: Vec<ToolFailure>,
}

/// Holds what every question of a run is asked with.
pub struct Asker<'a> {
    system: &'a dyn System,
    scratch: PathBuf,
    kept: Kept,
    pin: String,
    /// The files that perch is installed from, and a digest of them.
    files: Files,
    lock: String,
    /// The install, made when the first question is owed.
    installed: OnceLock<Result<Installed, ToolFailure>>,
    endpoint: String,
    model: String,
}

impl<'a> Asker<'a> {
    /// Returns what a run asks with: perch at its pin, and the endpoint
    /// and the model that the environment names.
    ///
    /// # Errors
    ///
    /// Returns a failure of perch when it has no pin, of `xtask` when a
    /// file of the pin cannot be read, or of perch when no endpoint is
    /// named, since perch would then ask a service that the pin and the
    /// kept answers know nothing of.
    pub fn new(context: &Context, system: &'a dyn System) -> Result<Self, ToolFailure> {
        let scratch = context.scratch("semantic");
        let pin = context.pin(perch::TOOL).ok_or_else(|| {
            ToolFailure::new(
                perch::TOOL,
                "The tool `perch` has no pin.",
                &format!(
                    "Add `perch = \"<version>\"` under `[package.metadata.pins]` in `{}`.",
                    context.manifest()
                ),
            )
        })?;
        let endpoint = system.var(ENDPOINT).filter(|url| !url.is_empty());
        let endpoint = endpoint.ok_or_else(|| {
            ToolFailure::new(
                perch::TOOL,
                &format!("`{ENDPOINT}` is not set, so perch has no endpoint to ask."),
                &format!("Set `{ENDPOINT}` to the endpoint's address and `PERCH_API_KEY` to its key, for this command alone."),
            )
        })?;
        let files = Files::read(context, system)?;
        Ok(Self {
            system,
            kept: Kept::under(&scratch),
            scratch,
            pin: pin.to_owned(),
            lock: files.digest(),
            files,
            installed: OnceLock::new(),
            endpoint,
            model: system.var(MODEL).unwrap_or_default(),
        })
    }

    /// The key of the answer of `put` for `question`: everything that
    /// decides the answer, and which asking of the question it is. The
    /// file's path is in the rule as it is shown.
    fn key(&self, question: &Question<'_>, put: &Put<'_>, recall: Recall) -> String {
        let (at, document) = put
            .document
            .as_ref()
            .map_or(("", ""), |(at, text)| (at.as_str(), text.as_str()));
        let again = match recall {
            Recall::Kept | Recall::Fresh => None,
            Recall::Again(turn) => Some(format!("asked again, {turn}")),
        };
        let shown = put.rule.shown(&question.path).to_string();
        let mut parts = vec![
            self.pin.as_str(),
            &self.lock,
            &self.endpoint,
            &self.model,
            &question.text,
            &shown,
            at,
            document,
        ];
        // The first asking keeps the key that it always had.
        parts.extend(again.as_deref());
        digest(&parts)
    }

    /// Answers every question: from what is kept where `recall` admits
    /// it, and from perch otherwise.
    #[must_use]
    pub fn answer(&self, questions: &[Question<'_>], recall: Recall) -> Answers {
        let mut answers = Answers {
            failures: questions.iter().filter_map(unread).collect(),
            ..Answers::default()
        };
        if !answers.failures.is_empty() {
            answers.ruled = questions
                .iter()
                .map(|question| vec![None; question.puts.len()])
                .collect();
            return answers;
        }
        let mut owed: Vec<(usize, Vec<usize>)> = Vec::new();
        for (index, question) in questions.iter().enumerate() {
            let mut ruled = Vec::new();
            let mut asks = Vec::new();
            for (at, put) in question.puts.iter().enumerate() {
                // A rule that sees its unit's whole file is never kept, so
                // none of its answers is here to recall.
                let kept = (recall != Recall::Fresh)
                    .then(|| {
                        let key = self.key(question, put, recall);
                        self.kept.recall(self.system, &key, &put.rule.id)
                    })
                    .flatten();
                if kept.is_some() {
                    answers.recalled += 1;
                } else {
                    asks.push(at);
                }
                ruled.push(kept);
            }
            answers.ruled.push(ruled);
            if !asks.is_empty() {
                owed.push((index, asks));
            }
        }
        if owed.is_empty() {
            return answers;
        }
        let installed = match self.installed() {
            Ok(installed) => installed,
            Err(failure) => {
                answers.failures.push(failure);
                return answers;
            }
        };
        for batch in owed.chunks(AT_ONCE) {
            let asked: Vec<Asked> = thread::scope(|threads| {
                let handles: Vec<_> = batch
                    .iter()
                    .map(|(index, asks)| {
                        let question = questions.get(*index);
                        threads.spawn(move || match question {
                            Some(question) => self.scan(question, asks, installed),
                            None => Asked::Failed(panicked()),
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| handle.join().unwrap_or_else(|_| Asked::Failed(panicked())))
                    .collect()
            });
            for ((index, asks), asked) in batch.iter().zip(asked) {
                self.absorb(&mut answers, questions, (*index, asks), asked, recall);
            }
            if answers.unanswered.is_some() || !answers.failures.is_empty() {
                break;
            }
        }
        answers
    }

    /// Returns the install of perch, made once for a run, when the first
    /// question is owed.
    fn installed(&self) -> Result<&Installed, ToolFailure> {
        let made = || install::ensure(&self.scratch, self.system, &self.pin, &self.files);
        self.installed
            .get_or_init(made)
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Scans `question` under the rules at `asks`, with the perch that is
    /// `installed`, in a view that is removed when the scan has ended.
    fn scan(&self, question: &Question<'_>, asks: &[usize], installed: &Installed) -> Asked {
        let puts: Vec<&Put<'_>> = asks
            .iter()
            .filter_map(|at| question.puts.get(*at))
            .collect();
        let rules = puts
            .iter()
            .map(|put| put.rule.shown(&question.path))
            .collect();
        let documents: Vec<(String, String)> =
            puts.iter().filter_map(|put| put.document.clone()).collect();
        let view = View::of(rules, &question.path, &question.text, &documents);
        let folder = view.folder(&self.scratch);
        let asked = match view.commit(self.system, &folder) {
            Ok(()) => perch::scan(self.system, &folder, installed, &question.path),
            Err(failure) => Asked::Failed(failure),
        };
        match (view::remove(self.system, &folder), asked) {
            (Err(left), Asked::Answered(_) | Asked::Unanswered { .. }) => Asked::Failed(left),
            (Ok(()) | Err(_), asked) => asked,
        }
    }

    /// Moves what one scan gave into `answers`, and keeps each answer.
    fn absorb(
        &self,
        answers: &mut Answers,
        questions: &[Question<'_>],
        (index, asks): (usize, &[usize]),
        asked: Asked,
        recall: Recall,
    ) {
        let Some(question) = questions.get(index) else {
            return;
        };
        let scan = match asked {
            Asked::Answered(scan) => scan,
            Asked::Unanswered { why, partial } => {
                let fired = partial.iter().flat_map(|ruled| {
                    let put = question.puts.iter().find(|put| put.rule.id == ruled.rule);
                    ruled
                        .answers
                        .iter()
                        .filter(move |answer| put.is_some_and(|put| fires(put.rule, answer)))
                });
                answers.fired_in_part += u32::try_from(fired.count()).unwrap_or(u32::MAX);
                answers.unanswered.get_or_insert(why);
                return;
            }
            Asked::Failed(failure) => {
                answers.failures.push(failure);
                return;
            }
        };
        answers.scans += 1;
        answers.requests += scan.requests;
        answers.cost += scan.cost;
        for at in asks {
            let Some(put) = question.puts.get(*at) else {
                continue;
            };
            let Some(ruled) = scan.rules.iter().find(|ruled| ruled.rule == put.rule.id) else {
                answers.failures.push(ToolFailure::new(
                    perch::TOOL,
                    &format!(
                        "The report of the scan of `{}` does not name the rule `{}`, which the scan was given.",
                        question.path, put.rule.id
                    ),
                    "Run `cargo xtask doctor` to see that perch is at its pin, and run the command again.",
                ));
                continue;
            };
            if put.rule.each == Each::File && ruled.read == 0 {
                answers.failures.push(ToolFailure::new(
                    perch::TOOL,
                    &format!(
                        "The rule `{}`, a rule of whole files, read nothing of `{}`: perch left the file out.",
                        put.rule.id, question.path
                    ),
                    &format!(
                        "Give the rule an `except` that spares `{}`, and report what perch left out.",
                        question.path
                    ),
                ));
                continue;
            }
            if recall != Recall::Fresh && !put.rule.sees_file {
                let key = self.key(question, put, recall);
                self.kept.keep(self.system, &key, ruled);
            }
            if let Some(slot) = answers
                .ruled
                .get_mut(index)
                .and_then(|ruled| ruled.get_mut(*at))
            {
                *slot = Some(ruled.clone());
            }
        }
    }
}

/// The characters of a path that perch reads as a pattern's: a rule is
/// shown its file by the path, as its `where`.
const PATTERN: [char; 8] = ['*', '?', '[', ']', '{', '}', '!', '\\'];

/// Returns the failure of a question whose file perch would leave out in
/// silence, or `None` when perch reads the file under each of its rules.
///
/// perch leaves out a file of its own settings wherever a view holds it; a
/// file whose path it would read as a pattern that does not match it; and,
/// for a rule of methods or of tests, a file under a folder that it skips
/// ([`skips::above`]).
#[must_use]
pub fn unread(question: &Question<'_>) -> Option<ToolFailure> {
    let path = &question.path;
    let units: Vec<&str> = question
        .puts
        .iter()
        .filter(|put| put.rule.each != Each::File)
        .map(|put| put.rule.id.as_str())
        .collect();
    let name = path.rsplit('/').next().unwrap_or(path);
    let why = if name == ATTRIBUTES || path == SETTINGS {
        format!(
            "The file `{path}` is one that perch reads as its own settings in a view, so no rule can be put to it."
        )
    } else if let Some(character) = path.chars().find(|character| PATTERN.contains(character)) {
        format!(
            "The path `{path}` holds `{character}`, which perch reads as part of a pattern, so no rule can be shown the file by its path."
        )
    } else if let (false, Some(folder)) = (units.is_empty(), skips::above(path)) {
        format!(
            "The file `{path}` lies under a folder named `{folder}`, where perch reads no method and no test, so it cannot be put to {}.",
            crate::stages::quoted(&units)
        )
    } else {
        return None;
    };
    Some(ToolFailure::new(
        perch::TOOL,
        &why,
        &format!(
            "Give each rule that covers `{path}` an `except` that spares it, or move the file."
        ),
    ))
}

/// The failure of a scan's thread that stopped with a panic.
fn panicked() -> ToolFailure {
    ToolFailure::new(
        "xtask",
        "A scan stopped with a panic.",
        "Run `cargo xtask semantic` again, and report the panic's message.",
    )
}
