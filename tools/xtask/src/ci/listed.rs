// SPDX-License-Identifier: MIT OR Apache-2.0
//! `TEST-016` from the runner's own lists: `cargo xtask listed --base REF
//! --base-tree DIR --before FILE --after FILE`.
//!
//! The two files are what `cargo nextest list --message-format json` printed
//! for the workspace, at the base and in the change, each under the profile
//! that `verify` runs the tests under. A test is what the runner names: its
//! binary, such as `xtask::verify`, and its full name in that binary, such
//! as `ci::verdict::a_due_job_that_failed_is_red`. A test that the runner
//! runs at the base, and that the change's list does not hold, or holds and
//! does not run, is a finding, unless a commit of the branch carries a
//! `Test-Change` trailer that names it and says why.
//!
//! What follows from that identity:
//!
//! - a test moved to another file under the same `mod` path keeps its binary
//!   and its name: it is the same test, and no finding;
//! - a test whose function, `mod` path or binary is renamed is removed under
//!   one name and added under another: a finding for the name that went;
//! - a test that the base lists and does not run, an ignored one, promises
//!   nothing, so its removal is no finding; a test that the base runs and
//!   the change ignores, or keeps out of the run by a filter of the runner's
//!   configuration, is a finding, with the runner's reason;
//! - a doc test and a Python test are not listed by this runner, and are
//!   not compared: a test of either kind that goes is no finding here.
//!
//! The stage `known` reads the same from source, in a second, on a laptop
//! (`crate::known::weakened`). A reader of source can be told that a file is
//! there when Rust does not look at it: a `mod` line under a `cfg` that no
//! build sets, a file that is no target any more, a target that its manifest
//! switches off. The runner lists what it would run, and nothing else.
//!
//! A trailer names a test of the runner's when its value opens with
//! `<path>::<test>` and goes on with a reason: `<path>` is a file that the
//! base holds under the folder of the crate that owns the binary, and
//! `<test>` an end of the test's name, from a `::` on, that no other test
//! that the base runs in that crate ends with ([`named`]). So the trailer
//! that `known` asks for names the test here too, unless another test of the
//! crate ends as it does. The trailers are read by the reader of the known
//! findings (`crate::known::branch`), and the base's files by the reader of
//! the base (`crate::base`).
//!
//! The runner gives no file, so a finding is at the manifest of the crate
//! that owns the binary, line 1. A list of the base that holds no test that
//! runs is a failure, never a clean answer: it cannot show that none went.

pub mod named;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::changed::{self, Base, Change};
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure, relative};
use crate::known::branch::{self, TEST_CHANGE, Trailer};

use self::named::{Answered, Held};
use crate::known::weakened::LINT;
use crate::system::System;

use super::WORKFLOW;

/// Holds where the runner's two lists are, and the base's checkout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lists {
    /// The root of the base's checkout, which the base's list names its
    /// crates' folders under.
    pub tree: PathBuf,
    /// The file that holds the runner's list at the base.
    pub before: PathBuf,
    /// The file that holds the runner's list of the change.
    pub after: PathBuf,
}

/// Holds one test, as the runner lists it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Listed {
    /// The id of the binary that holds it, as the runner spells it.
    pub binary: String,
    /// Its full name in that binary.
    pub name: String,
    /// The folder of the crate that owns the binary, as the runner prints
    /// it: a whole path of the machine that listed it.
    pub folder: String,
    /// Why the runner does not run it; none when it runs it.
    pub kept_out: Option<String>,
}

/// Names how a test that the base runs is not run in the change.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gone {
    /// The change's list does not hold it.
    Removed,
    /// The change's list holds it, and the runner does not run it, for this
    /// reason of its own.
    KeptOut(String),
}

/// Holds one test that the base runs and the change does not.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lost {
    /// The id of the binary that held it.
    pub binary: String,
    /// Its full name in that binary.
    pub name: String,
    /// The folder of the crate that owns the binary, from the root of the
    /// base's checkout; empty for a crate at the root.
    pub folder: String,
    /// How it went.
    pub how: Gone,
}

/// Reads what `cargo nextest list --message-format json` printed: each test
/// of each binary, sorted by binary and name.
///
/// # Errors
///
/// Returns why, as a sentence, when the text is not such a list: a list
/// that cannot be read whole is never read in part.
pub fn read(text: &str) -> Result<Vec<Listed>, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("It is not JSON: {error}"))?;
    let suites = value
        .get("rust-suites")
        .and_then(Value::as_object)
        .ok_or("It holds no object `rust-suites`.")?;
    let mut tests = Vec::new();
    for (binary, suite) in suites {
        let folder = suite
            .get("cwd")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("The binary `{binary}` states no `cwd`."))?;
        let cases = suite
            .get("testcases")
            .and_then(Value::as_object)
            .ok_or_else(|| format!("The binary `{binary}` holds no object `testcases`."))?;
        for (name, case) in cases {
            let matched = case.pointer("/filter-match/status").and_then(Value::as_str);
            let kept_out = match matched {
                Some("matches") => None,
                Some(other) => Some(
                    case.pointer("/filter-match/reason")
                        .and_then(Value::as_str)
                        .unwrap_or(other)
                        .to_owned(),
                ),
                None => {
                    return Err(format!(
                        "The test `{name}` of `{binary}` states no `filter-match`."
                    ));
                }
            };
            tests.push(Listed {
                binary: binary.clone(),
                name: name.clone(),
                folder: folder.to_owned(),
                kept_out,
            });
        }
    }
    tests.sort();
    Ok(tests)
}

/// Returns each test that `before`, the base's list, runs and that `after`,
/// the change's, does not hold or does not run, by binary and name. `tree`
/// is the root of the base's checkout, which the base's folders are told
/// from.
#[must_use]
pub fn compare(before: &[Listed], after: &[Listed], tree: &Path) -> Vec<Lost> {
    let now: BTreeMap<(&str, &str), &Listed> = after
        .iter()
        .map(|test| ((test.binary.as_str(), test.name.as_str()), test))
        .collect();
    let mut lost: Vec<Lost> = before
        .iter()
        .filter(|test| test.kept_out.is_none())
        .filter_map(|test| {
            let how = match now.get(&(test.binary.as_str(), test.name.as_str())) {
                None => Gone::Removed,
                Some(kept) => Gone::KeptOut(kept.kept_out.clone()?),
            };
            Some(Lost {
                binary: test.binary.clone(),
                name: test.name.clone(),
                folder: relative(&test.folder, tree),
                how,
            })
        })
        .collect();
    lost.sort();
    lost
}

/// Returns the finding for each test of `lost` that no `Test-Change` trailer
/// of `trailers` admits, held to what the base holds, at the manifest of its
/// crate.
#[must_use]
pub fn findings(lost: &[Lost], trailers: &[Trailer], held: &Held) -> Vec<Finding> {
    lost.iter()
        .filter_map(|lost| {
            let (manifest, under) = if lost.folder.is_empty() {
                ("Cargo.toml".to_owned(), "the crate at the root".to_owned())
            } else {
                (
                    format!("{}/Cargo.toml", lost.folder),
                    format!("`{}/`", lost.folder),
                )
            };
            let unanswered = match named::answered(trailers, lost, held) {
                Answered::Admitted => return None,
                Answered::NoReason => {
                    format!("the `{TEST_CHANGE}` trailer that names it gives no reason")
                }
                Answered::NoFile(path) => format!(
                    "the `{TEST_CHANGE}` trailer that names it gives the path `{path}`, which is no file that the base holds under {under}"
                ),
                Answered::Shared { given, ends } => format!(
                    "the `{TEST_CHANGE}` trailer for `{given}` names none: {ends} tests that the base runs in this crate end so"
                ),
                Answered::Unnamed => format!(
                    "no commit of the branch carries a `{TEST_CHANGE}` trailer that names it"
                ),
            };
            let (name, binary) = (&lost.name, &lost.binary);
            let what = match &lost.how {
                Gone::Removed => format!(
                    "The runner runs the test `{name}` of `{binary}` at the base, and its list of the change does not hold it"
                ),
                Gone::KeptOut(why) => format!(
                    "The runner runs the test `{name}` of `{binary}` at the base, and in the change it lists it and does not run it (`{why}`)"
                ),
            };
            Some(Finding::new(
                LINT,
                &manifest,
                1,
                &format!("{what}, and {unanswered}."),
                &format!(
                    "Keep the test running, or add the trailer `{TEST_CHANGE}: <path>::<test> <reason>` to a commit of the branch: `<path>` is the file under {under} that held the test at the base, and `<test>` an end of `{}`, from a `::` on, that no other test of the crate ends with.",
                    named::whole(binary, name)
                ),
            ))
        })
        .collect()
}

/// Returns how many tests of `tests` the runner runs.
#[must_use]
pub fn run(tests: &[Listed]) -> usize {
    tests.iter().filter(|test| test.kept_out.is_none()).count()
}

/// The failure of `xtask` for a list that cannot be judged.
fn unread(what: &str) -> Outcome {
    Outcome::failed(ToolFailure::new(
        "xtask",
        what,
        &format!(
            "Write what `cargo nextest list --workspace --message-format json` prints at the base and in the change to the two files first, as `{WORKFLOW}` does."
        ),
    ))
}

/// The runner's list that the file at `path` holds, `whose` saying which.
fn list(system: &dyn System, path: &Path, whose: &str) -> Result<Vec<Listed>, Outcome> {
    let shown = path.display();
    let text = system.read(path).map_err(|why| {
        unread(&format!(
            "The file `{shown}`, the runner's list of {whose}, cannot be read: {why}"
        ))
    })?;
    read(&text).map_err(|why| {
        unread(&format!(
            "The file `{shown}`, the runner's list of {whose}, is no list of tests. {why}"
        ))
    })
}

/// Compares the two lists that `lists` names, reads the trailers of the
/// branch from `base` when a test went, and the files of the base that they
/// name, and returns the note of a clean comparison: how many tests were
/// compared, and how many went with a trailer that names each.
///
/// # Errors
///
/// Returns the outcome to print instead: the findings, or the failure that
/// stopped the comparison.
pub fn judge(
    context: &Context,
    system: &dyn System,
    base: &Base,
    lists: &Lists,
) -> Result<String, Outcome> {
    let before = list(system, &lists.before, "the base")?;
    let after = list(system, &lists.after, "the change")?;
    let ran = run(&before);
    if ran == 0 {
        return Err(unread(&format!(
            "The file `{}`, the runner's list of the base, holds no test that runs, and a list that holds none cannot show that none went.",
            lists.before.display()
        )));
    }
    let lost = compare(&before, &after, &lists.tree);
    if lost.is_empty() {
        return Ok(format!(
            "`listed` found each of the {ran} test(s) that the runner runs at the base still run in the change."
        ));
    }
    let root = &context.root;
    let (trailers, files) = match changed::read(system, root, base).map_err(Outcome::failed)? {
        Change::Known { from, .. } => {
            let trailers = branch::trailers(system, root, &from).map_err(Outcome::failed)?;
            let files = named::files(system, root, &from, &trailers).map_err(Outcome::failed)?;
            (trailers, files)
        }
        Change::Unknown(_) => (Vec::new(), BTreeSet::new()),
    };
    let held = Held {
        ran: before
            .iter()
            .filter(|test| test.kept_out.is_none())
            .map(|test| {
                (
                    relative(&test.folder, &lists.tree),
                    named::whole(&test.binary, &test.name),
                )
            })
            .collect(),
        files,
    };
    let mut outcome = Outcome::found(findings(&lost, &trailers, &held));
    outcome.settle();
    if outcome.findings.is_empty() {
        Ok(format!(
            "`listed` found {} of the {ran} test(s) that the runner runs at the base not run in the change, each named by a `{TEST_CHANGE}` trailer with its reason.",
            lost.len()
        ))
    } else {
        Err(outcome)
    }
}

#[cfg(test)]
mod tests;
