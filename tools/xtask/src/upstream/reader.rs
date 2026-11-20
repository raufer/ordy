// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the test functions of Python and of Rust files with ast-grep, the
//! tree's reader of syntax.
//!
//! The texts go to the tree's one reader of syntax ([`crate::syntax`]),
//! which reads a copy of each, kept in this part's folder of cargo's target
//! directory, and owes an answer for each: a copy with no answer was passed
//! over, which is ast-grep's failure, never "no tests".
//!
//! - **A Python test function** is a function whose name opens with `test`,
//!   at the top of its file or in a class, and in no other function. Its name
//!   is pytest's without parameters: the classes around it and its own name,
//!   joined with `::`. A name defined twice in one place is one test, at its
//!   last line.
//! - **A Rust test** is a function under an attribute `#[test]` or
//!   `#[<path>::test]`. Its name is the `mod`s around it and its own name,
//!   joined with `::`.
//!
//! **What a reader of syntax does not see:** which classes pytest collects,
//! since that follows a class's name, what it inherits and its `__init__`, so
//! a test function in a class that only other classes inherit is one test
//! function here, named after the class that defines it; a function that an
//! assignment or a decorator makes; a test that a macro writes; and a
//! project's own setting of which files and names hold tests.

use std::collections::BTreeMap;
use std::path::Path;

use crate::context::Context;
use crate::finding::Outcome;
use crate::syntax::found::{self, Match};
use crate::syntax::scan::{self, Asked};
use crate::syntax::{python, rust};
use crate::system::System;

/// The folder under the target directory that holds the copies of the texts
/// and the configuration.
pub const FOLDER: &str = "xtask/upstream";

/// The rules that ast-grep runs, in the order given to it.
pub const RULES: [&str; 6] = [
    python::FILE,
    python::DEF,
    python::CLASS,
    rust::FILE,
    rust::TEST,
    rust::SCOPE,
];

/// Holds one test function of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Test {
    /// Its name in its file: what is around it and its own name, joined
    /// with `::`.
    pub name: String,
    /// The line of its definition, counted from 1.
    pub line: u32,
}

/// Returns whether ast-grep reads tests in the file at `path`: a Python or a
/// Rust file, by its name.
#[must_use]
pub fn reads(path: &str) -> bool {
    let extension = Path::new(path).extension().and_then(|name| name.to_str());
    matches!(extension, Some("py" | "rs"))
}

/// Returns the tests of each of `paths`, files of the repository named from
/// its root, by path. A file that cannot be read as text is left out of the
/// answer; a file with no text holds no test.
///
/// # Errors
///
/// Returns the failure of a copy that cannot be written, or of ast-grep.
pub fn tests_of(
    context: &Context,
    system: &dyn System,
    paths: &[String],
) -> Result<BTreeMap<String, Vec<Test>>, Outcome> {
    let mut found = BTreeMap::new();
    let mut texts = Vec::new();
    for path in paths {
        let Ok(text) = system.read(&context.root.join(path)) else {
            continue;
        };
        if text.trim().is_empty() {
            found.insert(path.clone(), Vec::new());
            continue;
        }
        texts.push(scan::Text {
            copy: path.clone(),
            shown: format!("`{path}`"),
            text,
        });
    }
    let rules = crate::syntax::set(&RULES);
    let asked = Asked {
        folder: FOLDER,
        rules: &rules,
        wanted: "its tests",
    };
    let scanned = scan::scan(context, system, &asked, &texts)?;
    if !scanned.failures.is_empty() {
        return Err(Outcome {
            findings: Vec::new(),
            failures: scanned.failures,
        });
    }
    for (text, matches) in texts.into_iter().zip(scanned.read) {
        found.insert(text.copy, of_file(&matches.unwrap_or_default()));
    }
    Ok(found)
}

/// Whether `outer` is a class, a function or a `mod` that holds `inner` and
/// is not `inner` itself.
fn around(outer: &Match, inner: &Match) -> bool {
    matches!(
        outer.rule.as_str(),
        "python-def" | "python-class" | "rust-scope"
    ) && outer.holds(inner.start, inner.end)
        && (outer.start, outer.end) != (inner.start, inner.end)
}

/// Returns the tests of each file that `ast-grep scan --json=stream` answered
/// for, by the file as ast-grep printed it. A file that is not here was not
/// read: none of its text matched `python-file` or `rust-file`.
#[must_use]
pub fn read(stdout: &str) -> BTreeMap<String, Vec<Test>> {
    found::read(stdout)
        .into_iter()
        .map(|(file, matches)| (file, of_file(&matches)))
        .collect()
}

/// The tests of one file, from its matches, in the order of their lines.
fn of_file(matches: &[Match]) -> Vec<Test> {
    let mut lines: BTreeMap<String, u32> = BTreeMap::new();
    for found in matches {
        let test = match found.rule.as_str() {
            "python-def" => found.name.starts_with("test"),
            "rust-test" => true,
            _ => false,
        };
        if !test {
            continue;
        }
        let mut outer: Vec<&Match> = matches
            .iter()
            .filter(|outer| around(outer, found))
            .collect();
        if outer.iter().any(|outer| outer.rule == "python-def") {
            continue;
        }
        outer.sort_by_key(|outer| outer.start);
        let mut names: Vec<&str> = outer.iter().map(|outer| outer.name.as_str()).collect();
        names.push(&found.name);
        let line = lines.entry(names.join("::")).or_insert(found.line);
        *line = (*line).max(found.line);
    }
    let mut tests: Vec<Test> = lines
        .into_iter()
        .map(|(name, line)| Test { name, line })
        .collect();
    tests.sort_by(|left, right| (left.line, &left.name).cmp(&(right.line, &right.name)));
    tests
}

#[cfg(test)]
mod tests;
