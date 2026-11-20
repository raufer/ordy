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

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread;

use crate::context::Context;
use crate::finding::ToolFailure;
use crate::semantic::answers::{Kept, digest};
use crate::semantic::install::{self, Installed};
use crate::semantic::package::Files;
use crate::semantic::perch::{self, Asked, Ruled};
use crate::semantic::rules::Rule;
use crate::semantic::view::{RULES, View};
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

    /// The key of the answer of `put` for `question`.
    fn key(&self, question: &Question<'_>, put: &Put<'_>) -> String {
        let (at, document) = put
            .document
            .as_ref()
            .map_or(("", ""), |(at, text)| (at.as_str(), text.as_str()));
        digest(&[
            &self.pin,
            &self.lock,
            &self.endpoint,
            &self.model,
            &question.path,
            &question.text,
            &put.rule.shown(&question.path),
            at,
            document,
        ])
    }

    /// Answers every question: from what is kept where `recall` admits
    /// it, and from perch otherwise.
    #[must_use]
    pub fn answer(&self, questions: &[Question<'_>], recall: Recall) -> Answers {
        let mut answers = Answers::default();
        let mut owed: Vec<(usize, Vec<usize>)> = Vec::new();
        for (index, question) in questions.iter().enumerate() {
            let mut ruled = Vec::new();
            let mut asks = Vec::new();
            for (at, put) in question.puts.iter().enumerate() {
                // A rule that sees its unit's whole file is never kept, so
                // none of its answers is here to recall.
                let kept = (recall == Recall::Kept)
                    .then(|| {
                        self.kept
                            .recall(self.system, &self.key(question, put), &put.rule.id)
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
                            None => Asked::Unanswered("No question.".to_owned()),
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
    /// `installed`.
    fn scan(&self, question: &Question<'_>, asks: &[usize], installed: &Installed) -> Asked {
        let puts: Vec<&Put<'_>> = asks
            .iter()
            .filter_map(|at| question.puts.get(*at))
            .collect();
        let rules: String = puts
            .iter()
            .map(|put| put.rule.shown(&question.path))
            .collect();
        let mut files = vec![
            (RULES.to_owned(), rules),
            (question.path.clone(), question.text.clone()),
        ];
        for put in &puts {
            if let Some(document) = &put.document
                && !files.iter().any(|(path, _)| *path == document.0)
            {
                files.push(document.clone());
            }
        }
        let view = View { files };
        match view.commit(self.system, &self.scratch) {
            Ok(folder) => perch::scan(self.system, &folder, installed, &question.path),
            Err(failure) => Asked::Failed(failure),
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
        let scan = match asked {
            Asked::Answered(scan) => scan,
            Asked::Unanswered(why) => {
                answers.unanswered.get_or_insert(why);
                return;
            }
            Asked::Failed(failure) => {
                answers.failures.push(failure);
                return;
            }
        };
        let Some(question) = questions.get(index) else {
            return;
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
            if recall == Recall::Kept && !put.rule.sees_file {
                self.kept.keep(self.system, &self.key(question, put), ruled);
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

/// The failure of a scan's thread that stopped with a panic.
fn panicked() -> ToolFailure {
    ToolFailure::new(
        "xtask",
        "A scan stopped with a panic.",
        "Run `cargo xtask semantic` again, and report the panic's message.",
    )
}

/// Names why a rule has no document to send with a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lacking {
    /// The rule names a path from the root, and no file is there.
    Named(String),
    /// The rule names a file, and no folder above the unit holds one of
    /// that name: perch does not put the rule to such a file.
    Nearest,
}

/// Returns the document that `rule` sends with the file at `path`: the file
/// that its `context` names from the root, or the nearest file of that name
/// in the folder of `path` or above it. `Ok(None)` when the rule states no
/// document.
///
/// # Errors
///
/// Returns [`Lacking`] when the rule states a document and none is there.
pub fn document(
    system: &dyn System,
    root: &Path,
    rule: &Rule,
    path: &str,
) -> Result<Option<(String, String)>, Lacking> {
    let Some(named) = &rule.context else {
        return Ok(None);
    };
    if named.contains('/') {
        return match system.read(&root.join(named)) {
            Ok(text) => Ok(Some((named.clone(), text))),
            Err(_) => Err(Lacking::Named(named.clone())),
        };
    }
    let mut folder = Path::new(path).parent();
    while let Some(inside) = folder {
        let at = inside.join(named).to_string_lossy().replace('\\', "/");
        if let Ok(text) = system.read(&root.join(&at)) {
            return Ok(Some((at, text)));
        }
        folder = inside.parent();
    }
    Err(Lacking::Nearest)
}
