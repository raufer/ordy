// SPDX-License-Identifier: MIT OR Apache-2.0
//! `TEST-016`: a test that the change removes, marks to be skipped, or
//! loosens is a finding, unless a commit of the branch carries a
//! `Test-Change` trailer that names that test and says why.
//!
//! Every changed Rust file that the base holds is read, in the base and in
//! the change, through [`Reader`]; [`crate::known::facts`] says what is read
//! of each. A test is matched by its name in its file. One that the base
//! holds and the change does not is removed: a test moved to another file or
//! renamed is a removal there and an addition elsewhere. One under a skip
//! whose text the base does not hold is skipped. Loosened is what a machine
//! can see of it: fewer oracles in a test that remains, or an oracle put
//! under a guard that it did not stand under.
//!
//! A file that the change leaves with no `mod` line that stands takes every
//! test in it, as [`crate::known::declared`] finds such files: each test is
//! a finding at its own file, read at the base.
//!
//! A trailer names a test when its value is the test's path, `::`, and its
//! name in the file, such as
//! `tools/xtask/src/finding.rs::tests::a_finding_exits_one`, and then the
//! reason.

use std::collections::BTreeMap;
use std::path::Path;

use crate::changed::Changed;
use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::known::branch::{self, Named, Spelling, TEST_CHANGE, Trailer};
use crate::known::declared::{self, Roots, Taken, Unhooked, gained};
use crate::known::facts::Test;
use crate::known::reader::Reader;
use crate::system::System;

/// The id of a test removed, skipped or loosened without its trailer.
pub const LINT: &str = "TEST-016";

/// Returns whether a file at `path` holds tests that `TEST-016` reads.
#[must_use]
pub fn holds_tests(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "rs")
}

/// Names how a test promises less in the change than in the base.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weakening {
    /// The base holds it and the change does not.
    Removed,
    /// The change puts it under this skip.
    Skipped(String),
    /// It holds fewer oracles.
    Loosened {
        /// The base's count.
        before: usize,
        /// The change's count.
        after: usize,
    },
    /// The change puts one of its oracles under this guard.
    Guarded(String),
    /// The change takes away the `mod` line that leads to its file.
    Unhooked(Unhooked),
}

/// Holds one test that promises less, and how.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Weakened {
    /// The test's name in its file.
    pub test: String,
    /// Its line in the change; 1 when it is removed.
    pub line: u32,
    /// How it promises less.
    pub how: Weakening,
}

/// Returns each test of `base` that promises less in `head`, in the base's
/// order. Two tests of one name in a file are matched in their order.
#[must_use]
pub fn compare(base: &[Test], head: &[Test]) -> Vec<Weakened> {
    let mut by_name: BTreeMap<&str, Vec<&Test>> = BTreeMap::new();
    for test in head.iter().rev() {
        by_name.entry(&test.name).or_default().push(test);
    }
    let mut found = Vec::new();
    for was in base {
        let Some(now) = by_name.get_mut(was.name.as_str()).and_then(Vec::pop) else {
            found.push(weakened(was, 1, Weakening::Removed));
            continue;
        };
        if let Some(skip) = gained(&was.skips, &now.skips) {
            found.push(weakened(now, now.line, Weakening::Skipped(skip)));
        }
        if now.oracles < was.oracles {
            let how = Weakening::Loosened {
                before: was.oracles,
                after: now.oracles,
            };
            found.push(weakened(now, now.line, how));
        } else if let Some(guard) = guarded(was, now) {
            found.push(weakened(now, now.line, Weakening::Guarded(guard)));
        }
    }
    found
}

/// The guard that `now` puts an oracle under, where it holds as many
/// oracles as `was` or more: an oracle that stood under no guard stands
/// under one, or one that stood under a guard stands under another. An
/// oracle that loses its guard, and one that the change adds under a guard,
/// are none.
fn guarded(was: &Test, now: &Test) -> Option<String> {
    let count = |guards: &[String], text: &String| guards.iter().filter(|own| *own == text).count();
    let free = |test: &Test| test.oracles.saturating_sub(test.guards.len());
    // The guards are sorted, so each text of the base is told once.
    let mut texts: Vec<&String> = was.guards.iter().collect();
    texts.dedup();
    // The base's guarded oracles that the change holds under that guard no
    // more, against those that it freed of any guard.
    let lost: usize = texts
        .iter()
        .map(|text| count(&was.guards, text).saturating_sub(count(&now.guards, text)))
        .sum();
    let freed = free(now).saturating_sub(free(was));
    if free(now) >= free(was) && lost <= freed {
        return None;
    }
    now.guards
        .iter()
        .find(|text| count(&now.guards, text) > count(&was.guards, text))
        .cloned()
}

fn weakened(test: &Test, line: u32, how: Weakening) -> Weakened {
    Weakened {
        test: test.name.clone(),
        line,
        how,
    }
}

/// Returns the finding for each test of the file at `path` that promises
/// less and that no `Test-Change` trailer names with its reason.
#[must_use]
pub fn findings(path: &str, weakened: &[Weakened], trailers: &[Trailer]) -> Vec<Finding> {
    weakened
        .iter()
        .filter_map(|weakened| {
            let test = &weakened.test;
            let id = format!("{path}::{test}");
            let unanswered = match branch::named(trailers, TEST_CHANGE, &id, Spelling::Flat) {
                Named::WithReason => return None,
                Named::WithoutReason => {
                    format!("the `{TEST_CHANGE}` trailer that names it gives no reason")
                }
                Named::No => format!(
                    "no commit of the branch carries a `{TEST_CHANGE}` trailer that names it"
                ),
            };
            let what = match &weakened.how {
                Weakening::Removed => {
                    format!("The change removes the test `{test}`, which the base holds")
                }
                Weakening::Skipped(skip) => {
                    format!("The change puts the test `{test}` under `{skip}`, so it may not run")
                }
                Weakening::Loosened { before, after } => format!(
                    "The test `{test}` holds {after} oracle(s) where the base holds {before}"
                ),
                Weakening::Guarded(guard) => format!(
                    "The change puts an oracle of the test `{test}` under `{guard}`, so it may not run"
                ),
                Weakening::Unhooked(Unhooked { name, parent, how }) => {
                    let taken = match how {
                        Taken::Removed => format!("removes `mod {name};` from `{parent}`"),
                        Taken::Deleted => {
                            format!("deletes `{parent}`, which declares `mod {name};`")
                        }
                        Taken::Skipped(skip) => {
                            format!("puts `mod {name};` under `{skip}` in `{parent}`")
                        }
                    };
                    format!(
                        "The change {taken}, so the test `{test}` of this file may not be compiled"
                    )
                }
            };
            Some(Finding::new(
                LINT,
                path,
                weakened.line,
                &format!("{what}, and {unanswered}."),
                &format!(
                    "Keep the test and change the code, or add the trailer `{TEST_CHANGE}: {id} <reason>` to a commit of the branch."
                ),
            ))
        })
        .collect()
}

/// Reads the tests of each changed file that holds tests, in the base at
/// `from` and in the change, and returns what `TEST-016` finds.
#[must_use]
pub fn judge(
    context: &Context,
    system: &dyn System,
    from: Option<&str>,
    changed: &[&Changed],
    trailers: &[Trailer],
) -> Outcome {
    let Some(from) = from else {
        return Outcome::default();
    };
    let mut reader = Reader::new(context, system, from);
    let mut outcome = match weakenings(&mut reader, &Roots::new(context), changed) {
        Ok(found) => Outcome::found(
            found
                .iter()
                .flat_map(|(path, weakened)| findings(path, weakened, trailers))
                .collect(),
        ),
        Err(failed) => failed,
    };
    // A file that could not be read is a failure beside what the rest gave.
    outcome.failures.extend(reader.failures);
    outcome
}

/// Every test that promises less, by its file: those of the changed files,
/// then those of the files that the change leaves with no `mod` line.
fn weakenings(
    reader: &mut Reader<'_>,
    roots: &Roots,
    changed: &[&Changed],
) -> Result<BTreeMap<String, Vec<Weakened>>, Outcome> {
    let paths: Vec<&str> = changed.iter().map(|file| file.path.as_str()).collect();
    let deleted: Vec<&str> = changed
        .iter()
        .filter(|file| file.deleted)
        .map(|file| file.path.as_str())
        .collect();
    let head = reader.changed(&paths, &deleted)?;
    let mut found: BTreeMap<String, Vec<Weakened>> = BTreeMap::new();
    for (path, base) in &reader.base {
        let now = head.get(path).map_or(&[][..], |facts| &facts.tests);
        found.insert(path.clone(), compare(&base.tests, now));
    }
    for (file, line) in declared::orphaned(reader, roots, &head, &deleted)? {
        let tests = reader.base.get(&file).map_or(&[][..], |facts| &facts.tests);
        let known = found.entry(file).or_default();
        for test in tests {
            // A test that the change also removes is told once, as removed.
            if !known.iter().any(|weakened| weakened.test == test.name) {
                let how = Weakening::Unhooked(line.clone());
                known.push(weakened(test, test.line, how));
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
