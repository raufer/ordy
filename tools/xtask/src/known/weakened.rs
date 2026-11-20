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
//! can see of it: fewer oracles in a test that remains.
//!
//! A `mod <name>;` that the change removes, or puts under such a skip,
//! takes every test of the file it declares with it, and of each file that
//! one declares in turn: each is a finding at its own file, read at the base.
//!
//! A trailer names a test when its value is the test's path, `::`, and its
//! name in the file, such as
//! `tools/xtask/src/finding.rs::tests::a_finding_exits_one`, and then the
//! reason.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::changed::Changed;
use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::known::branch::{self, Named, TEST_CHANGE, Trailer};
use crate::known::facts::{Declared, Facts, Test};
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
    /// The change removes the `mod` line that declares its file, from this
    /// file.
    Undeclared {
        /// The `mod`'s name.
        name: String,
        /// The file that declared it.
        parent: String,
    },
    /// The change puts the `mod` line that declares its file under this
    /// skip, in this file.
    DeclaredOff {
        /// The `mod`'s name.
        name: String,
        /// The file that declares it.
        parent: String,
        /// The skip's text.
        skip: String,
    },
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

/// The first skip of `now` that `was` does not hold.
fn gained(was: &[String], now: &[String]) -> Option<String> {
    now.iter().find(|skip| !was.contains(skip)).cloned()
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
        }
    }
    found
}

fn weakened(test: &Test, line: u32, how: Weakening) -> Weakened {
    Weakened {
        test: test.name.clone(),
        line,
        how,
    }
}

/// Returns each `mod <name>;` of `base` that the change removes or puts
/// under a skip, with what that does to the tests of its file. A `mod` is
/// matched by its name and its `#[path]`, two of one name in their order;
/// one that a `mod` with a body holds is not followed.
#[must_use]
pub fn unhooked(parent: &str, base: &Facts, head: &Facts) -> Vec<(Declared, Weakening)> {
    let mut left: Vec<&Declared> = head.declared.iter().rev().collect();
    let mut found = Vec::new();
    for was in base.declared.iter().filter(|was| !was.nested) {
        let at = left
            .iter()
            .rposition(|now| now.name == was.name && now.path == was.path);
        let how = match at.map(|at| left.remove(at)) {
            None => Weakening::Undeclared {
                name: was.name.clone(),
                parent: parent.to_owned(),
            },
            Some(now) => match gained(&was.skips, &now.skips) {
                None => continue,
                Some(skip) => Weakening::DeclaredOff {
                    name: was.name.clone(),
                    parent: parent.to_owned(),
                    skip,
                },
            },
        };
        found.push((was.clone(), how));
    }
    found
}

/// Returns the files that `declared` may name when `parent` declares it,
/// the likeliest folder first: in each folder, `<name>.rs` and
/// `<name>/mod.rs`; or the one file that its `#[path]` names.
#[must_use]
pub fn candidates(parent: &str, declared: &Declared) -> Vec<Vec<String>> {
    let (folder, file) = parent.rsplit_once('/').unwrap_or(("", parent));
    let under = |folder: &str, rest: &str| {
        let mut parts: Vec<&str> = Vec::new();
        for part in folder.split('/').chain(rest.split('/')) {
            match part {
                "" | "." => {}
                ".." => drop(parts.pop()),
                part => parts.push(part),
            }
        }
        parts.join("/")
    };
    if let Some(path) = &declared.path {
        return vec![vec![under(folder, path)]];
    }
    let name = &declared.name;
    let pair = |folder: &str| {
        vec![
            under(folder, &format!("{name}.rs")),
            under(folder, &format!("{name}/mod.rs")),
        ]
    };
    if matches!(file, "mod.rs" | "lib.rs" | "main.rs") {
        return vec![pair(folder)];
    }
    let own = under(folder, file.strip_suffix(".rs").unwrap_or(file));
    vec![pair(&own), pair(folder)]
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
            let unanswered = match branch::named(trailers, TEST_CHANGE, &id) {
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
                Weakening::Undeclared { name, parent } => format!(
                    "The change removes `mod {name};` from `{parent}`, so the test `{test}` of this file is not compiled"
                ),
                Weakening::DeclaredOff { name, parent, skip } => format!(
                    "The change puts `mod {name};` under `{skip}` in `{parent}`, so the test `{test}` of this file may not be compiled"
                ),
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
    match weakenings(&mut reader, changed) {
        Ok(found) => Outcome::found(
            found
                .iter()
                .flat_map(|(path, weakened)| findings(path, weakened, trailers))
                .collect(),
        ),
        Err(failed) => failed,
    }
}

/// Every test that promises less, by its file: those of the changed files,
/// then those of the files whose `mod` line the change removes or skips.
fn weakenings(
    reader: &mut Reader<'_>,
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
    let mut work = Vec::new();
    for (path, base) in &reader.base {
        let now = head.get(path).cloned().unwrap_or_default();
        found.insert(path.clone(), compare(&base.tests, &now.tests));
        if !deleted.contains(&path.as_str()) {
            work.extend(
                unhooked(path, base, &now)
                    .into_iter()
                    .map(|(declared, how)| (path.clone(), declared, how)),
            );
        }
    }
    let mut seen: BTreeSet<String> = deleted.iter().map(|path| (*path).to_owned()).collect();
    while let Some((parent, declared, how)) = work.pop() {
        for group in candidates(&parent, &declared) {
            let files = reader.at_base(&group)?;
            for file in files.iter().filter(|file| seen.insert((*file).clone())) {
                let facts = reader.base.get(file).cloned().unwrap_or_default();
                let known = found.entry(file.clone()).or_default();
                for test in &facts.tests {
                    if !known.iter().any(|weakened| weakened.test == test.name) {
                        known.push(weakened(test, test.line, how.clone()));
                    }
                }
                let inner = facts.declared.into_iter().filter(|inner| !inner.nested);
                work.extend(inner.map(|inner| (file.clone(), inner, how.clone())));
            }
            if !files.is_empty() {
                break;
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
