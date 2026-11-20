// SPDX-License-Identifier: MIT OR Apache-2.0
//! The upstream lint, `UPSTREAM-001`: holds the ledger of `upstream/` to the
//! copies beside it, each copy to its pin, and both to the base of a change.
//!
//! A copy is a folder of `upstream/`: another project's published tests, as
//! the commit of its `PIN.toml` holds them ([`pin`]). The ledger is
//! `upstream/ledger.toml`, one row for each test function of the copies
//! ([`ledger`]). The test functions are read by syntax ([`reader`]), in each
//! file of a copy named `test_*.py` or `*_test.py`. The lint holds that:
//!
//! - every test function of a copy has a row, and every row names a test
//!   function that its copy holds ([`judge::accounted`]);
//! - a row that is `covered` names a test that this repository holds, in a
//!   Rust or a Python file outside `upstream/` ([`judge::covering`],
//!   [`judge::covered`]);
//! - each copy has a pin that reads, and holds no file that its pin leaves
//!   out;
//! - against the base, no row goes back to `not yet covered`, no row is
//!   removed while its copy holds its test, the rows of a copy that are not
//!   yet covered rise only in a change that moves the copy, and no file of a
//!   copy changes in a change that does not ([`base`]). A copy moves when
//!   the `commit` of its pin differs from the base's; a pin that is touched
//!   and whose `commit` stands moves nothing, and admits one file in or out
//!   for each entry that its `omitted` loses or gains ([`moved`]).
//!
//! The base is the one that `verify` measures the change from, read through
//! [`Context::against`], so that the lint judges the same under `--all`.
//! Where no base is known, as outside a git repository, the last of the four
//! is not judged, and the stage's note says so.
//!
//! Not judged: that a copy's files are byte for byte those of its pin's
//! commit, and that the `commit` is the one its `tag` names, which only the
//! upstream repository can say; a row's `reason`, which a person reads; and
//! whether a test that covers a row holds what the upstream test holds.

pub mod base;
pub mod judge;
pub mod ledger;
pub mod moved;
pub mod pin;
pub mod reader;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::stage::{Decision, Kind, Stage};
use crate::system::System;
use crate::upstream::base::Was;
use crate::upstream::judge::Held;
use crate::upstream::ledger::LINT;
use crate::upstream::moved::Leave;
use crate::upstream::pin::Pin;

/// The folder that holds the copies and the ledger, from the root.
pub const FOLDER: &str = "upstream";

/// How many folders deep a copy is read: far deeper than a project's tests
/// lie, so that a folder that leads back into itself ends.
const DEPTH: usize = 64;

/// The stage that holds the ledger, the copies and their pins.
#[derive(Clone, Copy, Debug)]
pub struct Upstream;

impl Stage for Upstream {
    fn name(&self) -> &'static str {
        "upstream"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        match &context.change {
            Change::Unknown(_) => Decision::Run,
            Change::Known { paths, .. } if paths.iter().any(|changed| watched(&changed.path)) => {
                Decision::Run
            }
            Change::Known { .. } => Decision::Skip(
                context
                    .change
                    .untouched("nothing under `upstream/` and no Rust or Python file"),
            ),
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let copies = Copy::all(context, system);
        let mut outcome = Outcome::default();
        for copy in &copies {
            outcome.findings.extend(copy.faults.iter().cloned());
        }
        let against = match context.against() {
            Change::Unknown(_) => None,
            Change::Known { base, from, paths } => Some((base.as_str(), from.as_str(), paths)),
        };
        let (mut was, mut moved) = (Was::default(), Vec::new());
        if let Some((base, from, paths)) = against {
            match Based::read(context, system, &copies, from) {
                Ok(based) => {
                    outcome
                        .findings
                        .extend(based.findings(base, &copies, paths));
                    moved = based.moved();
                    was = based.was;
                }
                Err(failed) => {
                    outcome.failures.push(failed);
                    return outcome;
                }
            }
        }
        let read = system.read(&context.root.join(ledger::PATH));
        let rows = match read
            .map_err(|_| vec![unread()])
            .and_then(|text| ledger::read(&text))
        {
            Ok(rows) => rows,
            Err(faults) => {
                outcome.findings.extend(faults);
                return outcome;
            }
        };
        let held = match held(context, system, &copies) {
            Ok(held) => held,
            Err(failed) => {
                outcome.absorb(failed);
                return outcome;
            }
        };
        let names: Vec<String> = copies.iter().map(|copy| copy.name.clone()).collect();
        outcome
            .findings
            .extend(judge::accounted(&rows, &names, &held, &was.rows));
        let (files, misnamed) = judge::covering(&rows);
        outcome.findings.extend(misnamed);
        match reader::tests_of(context, system, &files) {
            Ok(ours) => outcome.findings.extend(judge::covered(&rows, &ours)),
            Err(failed) => outcome.absorb(failed),
        }
        if let Some((base, _, _)) = against {
            outcome
                .findings
                .extend(base::regressions(base, &was.rows, &rows, &moved));
        }
        outcome
    }

    fn detail(&self, context: &Context) -> Option<String> {
        match context.against() {
            Change::Unknown(_) => Some(
                "No base is known, so the ledger and the copies were held to each other, and not to what they were."
                    .to_owned(),
            ),
            Change::Known { .. } => None,
        }
    }
}

/// Returns whether a change to `path` can change the lint's verdict: a file
/// under `upstream/`, or a Rust or a Python file, in which a covered row may
/// name a test.
#[must_use]
pub fn watched(path: &str) -> bool {
    path.starts_with("upstream/") || reader::reads(path)
}

/// Returns whether pytest reads tests in a file of this name, by its
/// default: `test_*.py` or `*_test.py`.
#[must_use]
pub fn test_file(name: &str) -> bool {
    name.strip_suffix(".py")
        .is_some_and(|stem| stem.starts_with("test_") || stem.ends_with("_test"))
}

/// The finding for a ledger that cannot be read. It says nothing of the
/// system's own reason, whose words differ from one machine to the next.
fn unread() -> Finding {
    ledger::at(
        1,
        "The ledger, `upstream/ledger.toml`, is missing or is not UTF-8 text.",
        "Restore `upstream/ledger.toml`, which holds one row for each test function of the copies.",
    )
}

/// Holds what the base of a change says of the copies: what it holds of
/// `upstream/`, and what the change may do to each copy.
struct Based {
    /// What the base holds of `upstream/`.
    was: Was,
    /// What the change may do to each copy of the tree, by its name. A copy
    /// that the tree no longer holds is not here, and may not change.
    leaves: BTreeMap<String, Leave>,
}

impl Based {
    /// Reads the base at the commit `from`, and settles what the change may
    /// do to each copy from its pin there and its pin in the tree.
    fn read(
        context: &Context,
        system: &dyn System,
        copies: &[Copy],
        from: &str,
    ) -> Result<Self, ToolFailure> {
        let names: Vec<String> = copies.iter().map(|copy| copy.name.clone()).collect();
        let was = base::read_at(system, &context.root, from, &names)?;
        let leaves = names
            .into_iter()
            .map(|name| {
                let now = copies
                    .iter()
                    .find(|copy| copy.name == name)
                    .and_then(|copy| copy.pin.as_ref());
                let leave = moved::leave(was.pins.get(&name), now);
                (name, leave)
            })
            .collect();
        Ok(Self { was, leaves })
    }

    /// Returns the copies that the change moves.
    fn moved(&self) -> Vec<String> {
        self.leaves
            .iter()
            .filter(|(_, leave)| **leave == Leave::Moved)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Returns a finding for each thing that the change against `base` does
    /// to a pin and that its `commit` does not admit, and for each file of a
    /// copy that it touches and that the copy's leave does not admit.
    fn findings(&self, base: &str, copies: &[Copy], paths: &[Changed]) -> Vec<Finding> {
        let mut findings = Vec::new();
        for copy in copies {
            if let (Some(was), Some(now)) = (self.was.pins.get(&copy.name), &copy.pin) {
                let path = base::pin_of(&copy.name);
                findings.extend(moved::held(base, &path, was, now));
            }
        }
        findings.extend(base::unpinned(base, paths, &self.leaves));
        findings
    }
}

/// Holds one copy as the tree has it.
struct Copy {
    /// The name of its folder.
    name: String,
    /// Its files, each from the copy's folder, sorted.
    files: Vec<String>,
    /// Its pin, when it has one that reads.
    pin: Option<Pin>,
    /// The faults of its pin, and each file it holds that its pin leaves out.
    faults: Vec<Finding>,
}

impl Copy {
    /// Reads every copy: each folder of `upstream/`, with its files and the
    /// faults of its pin.
    fn all(context: &Context, system: &dyn System) -> Vec<Self> {
        let folder = context.root.join(FOLDER);
        let mut copies = Vec::new();
        for entry in system.list(&folder) {
            let mut files = Vec::new();
            walk(system, &entry, DEPTH, &mut files);
            let Some(name) = entry
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
            else {
                continue;
            };
            if files.is_empty() {
                continue;
            }
            let mut files: Vec<String> = files
                .iter()
                .filter_map(|file| file.strip_prefix(&entry).ok())
                .map(|file| file.to_string_lossy().replace('\\', "/"))
                .collect();
            files.sort_unstable();
            let (pin, faults) = pinned(context, system, &name, &files);
            copies.push(Self {
                name,
                files,
                pin,
                faults,
            });
        }
        copies
    }
}

/// Gathers every file under `folder`, to `depth` folders down. An entry with
/// nothing under it is a file.
pub(crate) fn walk(system: &dyn System, folder: &Path, depth: usize, into: &mut Vec<PathBuf>) {
    let Some(deeper) = depth.checked_sub(1) else {
        return;
    };
    for entry in system.list(folder) {
        let before = into.len();
        walk(system, &entry, deeper, into);
        if into.len() == before {
            into.push(entry);
        }
    }
}

/// The pin of the copy `name`, when it reads, with its faults when it does
/// not, and a finding for each of the copy's `files` that its pin leaves out.
fn pinned(
    context: &Context,
    system: &dyn System,
    name: &str,
    files: &[String],
) -> (Option<Pin>, Vec<Finding>) {
    let path = base::pin_of(name);
    let Ok(text) = system.read(&context.root.join(&path)) else {
        let missing = Finding::new(
            LINT,
            &path,
            1,
            &format!("The copy `{name}` has no pin: `{path}` is missing or is not UTF-8 text."),
            &format!(
                "Add `{path}`, which states the `repository`, the `tag` and the `commit` that the copy is taken at."
            ),
        );
        return (None, vec![missing]);
    };
    let pin = match pin::read(&path, &text) {
        Ok(pin) => pin,
        Err(faults) => return (None, faults),
    };
    let held = pin
        .omitted
        .iter()
        .filter(|omitted| files.contains(&omitted.path))
        .map(|omitted| {
            Finding::new(
                LINT,
                &path,
                omitted.line,
                &format!(
                    "The pin leaves out `{}`, and the copy holds a file of that name.",
                    omitted.path
                ),
                "Remove the file from the copy, or remove its entry from `omitted`.",
            )
        })
        .collect();
    (Some(pin), held)
}

/// Reads the test functions of every copy, by the copy and the file.
fn held(context: &Context, system: &dyn System, copies: &[Copy]) -> Result<Held, Outcome> {
    let mut asked: Vec<(String, &str, &str)> = Vec::new();
    for copy in copies {
        for file in &copy.files {
            let name = file.rsplit('/').next().unwrap_or(file);
            if test_file(name) {
                asked.push((format!("{FOLDER}/{}/{file}", copy.name), &copy.name, file));
            }
        }
    }
    let paths: Vec<String> = asked.iter().map(|(path, _, _)| path.clone()).collect();
    let mut read = reader::tests_of(context, system, &paths)?;
    let mut held = Held::new();
    for (path, copy, file) in asked {
        let Some(tests) = read.remove(&path) else {
            return Err(Outcome::failed(ToolFailure::new(
                "xtask",
                &format!(
                    "The upstream test file `{path}` cannot be read as text, so its tests cannot be read."
                ),
                "Read the file by hand to see what stops it; the tool reads the tests of a file in UTF-8.",
            )));
        };
        held.insert((copy.to_owned(), file.to_owned()), tests);
    }
    Ok(held)
}

#[cfg(test)]
mod tests;
