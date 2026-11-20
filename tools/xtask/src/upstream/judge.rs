// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the ledger to the copies, and each covered row to a test of this
//! repository: every test function of a copy has a row, every row names a
//! test function that its copy holds, and a row that is `covered` names a
//! test that the repository holds.

use std::collections::BTreeMap;

use crate::finding::Finding;
use crate::stages::quoted;
use crate::upstream::ledger::{self, LINT, Row, State};
use crate::upstream::reader::{self, Test};

/// The test functions of the copies: those of each test file, by the copy
/// and the file's path in it.
pub type Held = BTreeMap<(String, String), Vec<Test>>;

/// What to do with a row that is covered by no test of this repository.
const NAME_A_TEST: &str = "Name the test of this repository that covers the upstream test: its file from the root as `path`, and as `test` a Rust test by the `mod`s around it and its own name, joined with `::`, or a Python test as pytest names it.";

/// Returns a finding for each row whose copy `upstream/` does not hold or
/// whose test its copy does not hold, and for each test function of a copy
/// that has no row. `copies` names the copies, `held` their test functions,
/// and `was` the rows at the base, which tell a row that the change removes
/// from a row that never was.
#[must_use]
pub fn accounted(rows: &[Row], copies: &[String], held: &Held, was: &[Row]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut unknown: Vec<&str> = Vec::new();
    for row in rows {
        if !copies.contains(&row.copy) {
            if !unknown.contains(&row.copy.as_str()) {
                unknown.push(&row.copy);
                findings.push(ledger::at(
                    row.line,
                    &format!(
                        "The ledger holds rows for `{}`, and `upstream/` holds no copy of that name; its copies are {}.",
                        row.copy,
                        quoted(copies)
                    ),
                    "Remove the rows, or correct the name to that of the copy's folder.",
                ));
            }
            continue;
        }
        let key = (row.copy.clone(), row.file.clone());
        let holds = held
            .get(&key)
            .is_some_and(|tests| tests.iter().any(|test| test.name == row.test));
        if !holds {
            findings.push(ledger::at(
                row.line,
                &format!(
                    "The row names the test function `{}` of `{}`, and the copy `{}` holds no such test function.",
                    row.test, row.file, row.copy
                ),
                &format!(
                    "Remove the row, or correct it to a test function that `upstream/{}/{}` holds.",
                    row.copy, row.file
                ),
            ));
        }
    }
    for ((copy, file), tests) in held {
        for test in tests {
            let named =
                |row: &&Row| row.copy == *copy && row.file == *file && row.test == test.name;
            if rows.iter().any(|row| named(&row)) {
                continue;
            }
            let path = format!("upstream/{copy}/{file}");
            let (message, fix) = if was.iter().any(|row| named(&row)) {
                (
                    format!(
                        "The change removes the row of the upstream test function `{}` from `{}`, and the copy still holds the test.",
                        test.name,
                        ledger::PATH
                    ),
                    format!(
                        "Restore the row under `[{copy}.\"{file}\"]`, in the state it had; a row is removed only once its copy no longer holds its test."
                    ),
                )
            } else {
                (
                    format!(
                        "The upstream test function `{}` has no row in `{}`.",
                        test.name,
                        ledger::PATH
                    ),
                    format!(
                        "Add `\"{}\" = {{ state = \"not yet covered\" }}` under `[{copy}.\"{file}\"]`.",
                        test.name
                    ),
                )
            };
            findings.push(Finding::new(LINT, &path, test.line, &message, &fix));
        }
    }
    findings
}

/// Returns the files that the covered rows name and in which the tool reads
/// tests, each once, in order; and a finding for each covered row that names
/// a file of a copy, or a file in which the tool reads no test.
#[must_use]
pub fn covering(rows: &[Row]) -> (Vec<String>, Vec<Finding>) {
    let mut files = Vec::new();
    let mut findings = Vec::new();
    for row in rows {
        let State::Covered { path, .. } = &row.state else {
            continue;
        };
        if path.starts_with("upstream/") {
            findings.push(ledger::at(
                row.line,
                &format!(
                    "The row `{}` is covered by `{path}`, which is a file under `upstream/` and no test of this repository.",
                    row.test
                ),
                NAME_A_TEST,
            ));
        } else if !reader::reads(path) {
            findings.push(ledger::at(
                row.line,
                &format!(
                    "The row `{}` is covered by `{path}`, a file in which the tool reads no test: it reads them in Rust and in Python files.",
                    row.test
                ),
                NAME_A_TEST,
            ));
        } else {
            files.push(path.clone());
        }
    }
    files.sort_unstable();
    files.dedup();
    (files, findings)
}

/// Returns a finding for each covered row whose file the repository does not
/// hold, or holds without the test it names. `ours` holds the tests of each
/// file of [`covering`] that could be read.
#[must_use]
pub fn covered(rows: &[Row], ours: &BTreeMap<String, Vec<Test>>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for row in rows {
        let State::Covered { path, test } = &row.state else {
            continue;
        };
        if path.starts_with("upstream/") || !reader::reads(path) {
            continue;
        }
        match ours.get(path) {
            None => findings.push(ledger::at(
                row.line,
                &format!(
                    "The row `{}` is covered by `{path}`, and the repository holds no file of that name that reads as text.",
                    row.test
                ),
                NAME_A_TEST,
            )),
            Some(tests) if tests.iter().any(|ours| ours.name == *test) => {}
            Some(_) => findings.push(ledger::at(
                row.line,
                &format!(
                    "The row `{}` is covered by the test `{test}` of `{path}`, and that file holds no test of that name.",
                    row.test
                ),
                NAME_A_TEST,
            )),
        }
    }
    findings
}

#[cfg(test)]
mod tests;
