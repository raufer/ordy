// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the labelled cases against the rules and the tree, with no far
//! side.
//!
//! A case that cannot be asked measures nothing, and a case that names what
//! is no longer there goes stale in silence. So each of these is a finding
//! of [`LINT`](crate::semantic::LINT) at the case's line, whenever the cases
//! are read:
//!
//! - a case whose `rule` is no rule of the rule files; a rule that has a
//!   fault of its own is told at its own line, and its cases are left;
//! - a case whose target does not fit its rule: a unit, for a rule of
//!   whole files, or none, for a rule of methods or of tests;
//! - a case whose file is neither a planted text nor a file of the tree
//!   that reads as text, or is a link, which is never read through;
//! - a case whose unit its file's text does not open ([`opens`]).
//!
//! Only a case with none of these is asked. [`thrice`] says which rules
//! have no case to be held to, and are asked three times in its place.
//!
//! A rule lands with what measures it. So a rule that no case names is a
//! finding of [`LINT`](crate::semantic::LINT) at the rule's line
//! ([`unmeasured`]), unless it is one of those that are asked three times
//! and a text is planted where it reaches, its offender.

use std::path::Path;

use crate::finding::Finding;
use crate::semantic::LINT;
use crate::semantic::cases::{Case, Cases, PATH};
use crate::semantic::rules::{Each, FOLDER, Read, Rule};
use crate::system::System;

/// Holds what the cases gave against the rules and the tree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Every case that can be asked, in the file's order.
    pub askable: Vec<Case>,
    /// A finding for each case that cannot.
    pub faults: Vec<Finding>,
}

/// Returns whether `rule` is asked three times of each file, and judged by
/// two of the three: a rule of whole files that sends a document and that
/// none of `cases` names, such as one over a part's language.
#[must_use]
pub fn thrice(rule: &Rule, cases: &[Case]) -> bool {
    rule.each == Each::File
        && rule.context.is_some()
        && cases.iter().all(|case| case.rule != rule.id)
}

/// Returns a finding for each of `rules` that nothing of `listed` measures:
/// one that no case names, and that is not asked three times of an offender
/// planted where it reaches.
#[must_use]
pub fn unmeasured(rules: &[Rule], listed: &Cases) -> Vec<Finding> {
    let uncased = |rule: &&Rule| listed.cases.iter().all(|case| case.rule != rule.id);
    let planted = |rule: &Rule| listed.planted.iter().any(|text| rule.covers(&text.path));
    (rules.iter().filter(uncased))
        .filter(|rule| !(thrice(rule, &listed.cases) && planted(rule)))
        .map(|rule| {
            let (lacks, fix) = if thrice(rule, &listed.cases) {
                (
                    "has no labelled case, and no planted text stands where it reaches, so nothing measures that it fires",
                    format!("Plant an offender of the rule in `{PATH}`, at a path that the rule covers."),
                )
            } else {
                (
                    "has no labelled case",
                    format!("Add a case that must fire and exemplars that must stay quiet to `{PATH}`."),
                )
            };
            let message = format!("The rule `{}` {lacks}.", rule.id);
            Finding::new(LINT, &rule.file, rule.line, &message, &fix)
        })
        .collect()
}

/// Returns whether a line of `text` opens a function named `unit`: `fn` or
/// `def`, then the name, then `(` or `<`. The text is read line by line, in
/// the safe direction: a line of a string or of a comment that reads as one
/// counts, and only spares a finding.
#[must_use]
pub fn opens(text: &str, unit: &str) -> bool {
    let named = |line: &str, word: &str| {
        line.match_indices(word).any(|(at, _)| {
            let before = line.get(..at).and_then(|before| before.chars().next_back());
            let after = (line.get(at + word.len()..)).and_then(|rest| rest.strip_prefix(unit));
            before.is_none_or(|before| !before.is_alphanumeric() && before != '_')
                && after.is_some_and(|after| after.starts_with(['(', '<']))
        })
    };
    text.lines()
        .any(|line| named(line, "fn ") || named(line, "def "))
}

/// Judges each case of `listed` against the rules that `read` gave and the
/// tree at `root`.
#[must_use]
pub fn judge(system: &dyn System, root: &Path, read: &Read, listed: &Cases) -> Held {
    let mut held = Held::default();
    for case in &listed.cases {
        let Some(rule) = read.rules.iter().find(|rule| rule.id == case.rule) else {
            // A rule with a fault of its own is told there, once.
            if !read.unread && !read.unsound.contains(&case.rule) {
                held.faults.push(case.fault(&format!(
                    "The case names the rule `{}`, which `{FOLDER}/` does not hold.",
                    case.rule
                )));
            }
            continue;
        };
        match stale(system, root, rule, case, listed) {
            Some(why) => held.faults.push(case.fault(&why)),
            None => held.askable.push(case.clone()),
        }
    }
    held
}

/// Why `case` cannot be asked under `rule`, its own; `None` when it can.
fn stale(
    system: &dyn System,
    root: &Path,
    rule: &Rule,
    case: &Case,
    listed: &Cases,
) -> Option<String> {
    match (rule.each, &case.unit) {
        (Each::File, Some(_)) => {
            return Some(format!(
                "The case's target names a unit, and the rule `{}` is asked of whole files.",
                case.rule
            ));
        }
        (Each::Method | Each::Test, None) => {
            return Some(format!(
                "The case's target names no unit, and the rule `{}` is asked of each {}: the target is `<file>::<unit>`.",
                case.rule,
                rule.each.word()
            ));
        }
        (Each::File, None) | (Each::Method | Each::Test, Some(_)) => {}
    }
    let planted = listed.planted.iter().find(|text| text.path == case.path);
    let file = root.join(&case.path);
    let text = match planted {
        Some(planted) => planted.text.clone(),
        None if system.is_link(&file) => {
            return Some(format!(
                "The case's file, `{}`, is a link, and a link is never read through.",
                case.path
            ));
        }
        None => match system.read(&file) {
            Ok(text) => text,
            Err(_) => {
                return Some(format!(
                    "The case's file, `{}`, is no planted text and no file of the tree that reads as text.",
                    case.path
                ));
            }
        },
    };
    let unit = case.unit.as_ref().filter(|unit| !opens(&text, unit))?;
    Some(format!(
        "The case's target names `{unit}`, and `{}` opens no function of that name.",
        case.path
    ))
}

#[cfg(test)]
mod tests {
    use super::opens;

    /// A unit is found by the line that opens a function of its name.
    ///
    /// Scenario: a Rust text opens `total` plainly, `sum` as a public
    /// asynchronous function with a type's name after it, and `sum_all`;
    /// a Python text opens `test_total`, and `test_sum` asynchronously
    /// inside a class. Each text is asked for names that it opens, and for
    /// those that it does not: the opening of a longer name, the end of a
    /// longer name, a name that a comment gives with no `fn` or `def`, and
    /// two names that follow a longer word which only ends in `fn`.
    ///
    /// Expected behavior:
    /// - each name that a line opens is found, in either language;
    /// - `sum_a`, which only opens `sum_all`, is not found, and neither is
    ///   `all`, which only ends it;
    /// - `noted`, which a comment names without the word, is not found;
    /// - `hidden`, after `the_fn`, and `other`, after `defn`, are not found.
    #[test]
    fn a_unit_is_found_by_the_line_that_opens_a_function_of_its_name() {
        let rust = "fn total() {}\npub async fn sum<T>(of: T) {}\nfn sum_all() {}\n// noted here\n// the_fn hidden(x), and defn other(y)\n";
        let python = "def test_total() -> None:\n    pass\n\nclass A:\n    async def test_sum(self) -> None:\n        pass\n";

        for unit in ["total", "sum", "sum_all"] {
            assert!(opens(rust, unit), "{unit}");
        }
        for unit in ["test_total", "test_sum"] {
            assert!(opens(python, unit), "{unit}");
        }
        for unit in ["sum_a", "all", "noted", "otal", "hidden", "other"] {
            assert!(!opens(rust, unit), "{unit}");
        }
        assert!(!opens(python, "test_su"));
    }
}
