// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every test states its scenario (`TEST-005`): the doc of a test function
//! holds three parts, in this order, and a test whose doc lacks one is a
//! finding at its line.
//!
//! 1. A first line that is not empty and opens with neither label: what
//!    the test holds.
//! 2. A paragraph that opens with the label `Scenario:`: what is set up.
//! 3. The label `Expected behavior:`, alone on its line, followed by at
//!    least one item, a line that opens with `- `: what must come of it.
//!
//! A line inside a code fence of the doc is neither a label nor an item.
//!
//! Which functions are tests is said in [`crate::syntax::test`]. **The doc**
//! of a Rust test is its `///` lines, above its attributes or between them
//! and `fn` ([`crate::syntax::rust::DOC`]); of a Python test, its docstring
//! ([`crate::syntax::python::DOC`]). A line is read without the white space
//! around it.
//!
//! The lint judges the form and no more: whether each outcome that the doc
//! lists is asserted in the body is a review's to hold.
//!
//! **What a reader of syntax does not see,** and this lint therefore does
//! not hold: a test that a macro makes, which is judged by no lint of
//! tests; a doc written as a block comment or as a `doc` attribute, which
//! reads as no doc; and whether the words of a part say anything.
//!
//! A finding of this lint is mended and never listed in `known.toml`.

use crate::finding::Finding;
use crate::syntax::copy::slice;
use crate::syntax::found::Match;
use crate::syntax::test;

/// The id of a test whose doc lacks a part.
pub const LINT: &str = "TEST-005";

/// The label that opens the paragraph of what is set up.
pub const SCENARIO: &str = "Scenario:";

/// The label that opens the list of what must come of it.
pub const EXPECTED: &str = "Expected behavior:";

/// Names what the doc of a test lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lack {
    /// Its first line is empty.
    FirstLine,
    /// No paragraph opens with `Scenario:`.
    Scenario,
    /// It holds no `Expected behavior:`.
    Expected,
    /// No item follows `Expected behavior:`.
    Item,
    /// `Expected behavior:` stands before `Scenario:`.
    Order,
}

/// Returns what the doc `lines` lack of the three parts, in the order of
/// the parts.
#[must_use]
pub fn lacks(lines: &[&str]) -> Vec<Lack> {
    // A line of a code fence, or inside one, reads as an empty line here.
    let mut fenced = false;
    let lines: Vec<&str> = lines
        .iter()
        .map(|line| {
            let line = line.trim();
            let fence = line.starts_with("```");
            let inside = fenced || fence;
            fenced ^= fence;
            if inside { "" } else { line }
        })
        .collect();
    let opens_paragraph =
        |at: usize| at > 0 && lines.get(at - 1).is_some_and(|above| above.is_empty());
    let scenario = lines
        .iter()
        .enumerate()
        .position(|(at, line)| line.starts_with(SCENARIO) && opens_paragraph(at));
    let expected = lines.iter().position(|line| *line == EXPECTED);
    let label = |line: &&str| line.starts_with(SCENARIO) || line.starts_with(EXPECTED);
    let mut found = Vec::new();
    if lines
        .first()
        .is_none_or(|first| first.is_empty() || label(first))
    {
        found.push(Lack::FirstLine);
    }
    if scenario.is_none() {
        found.push(Lack::Scenario);
    }
    match expected {
        None => found.push(Lack::Expected),
        Some(at) => {
            let items = lines.get(at + 1..).unwrap_or_default();
            if !items.iter().any(|line| line.starts_with("- ")) {
                found.push(Lack::Item);
            }
        }
    }
    if scenario
        .zip(expected)
        .is_some_and(|(scenario, expected)| expected < scenario)
    {
        found.push(Lack::Order);
    }
    found
}

/// What happened, for a test named `name` whose doc lacks `lacks`; `None`
/// when it lacks nothing.
fn said(name: &str, lacks: &[Lack]) -> Option<String> {
    let parts: Vec<&str> = lacks
        .iter()
        .filter_map(|lack| match lack {
            Lack::FirstLine => Some("no first line that says what the test holds"),
            Lack::Scenario => Some("no paragraph that opens with `Scenario:`"),
            Lack::Expected => Some("no `Expected behavior:` list"),
            Lack::Item => Some("no item under `Expected behavior:`"),
            Lack::Order => None,
        })
        .collect();
    let missing = match parts.split_last() {
        None => None,
        Some((last, [])) => Some(format!("holds {last}")),
        Some((last, before)) => Some(format!("holds {} and {last}", before.join(", "))),
    };
    let order = lacks
        .contains(&Lack::Order)
        .then_some("states `Expected behavior:` before `Scenario:`");
    let what = match (missing, order) {
        (None, None) => return None,
        (Some(missing), None) => missing,
        (None, Some(order)) => order.to_owned(),
        (Some(missing), Some(order)) => format!("{missing}, and {order}"),
    };
    Some(format!("The doc of the test `{name}` {what}."))
}

/// Names the language of a file, which says how a test's doc is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// Rust: the doc is `///` lines.
    Rust,
    /// Python: the doc is the function's docstring.
    Python,
}

impl Language {
    /// The fix, with the skeleton of a doc in this language.
    const fn fix(self) -> &'static str {
        match self {
            Self::Rust => {
                "Write the doc in three parts, in this order: a first line that says what the test holds, a paragraph that opens with `Scenario:`, and `Expected behavior:` followed by a list of what must come of it, each item on a line that opens with `- `. As `///` lines above the test: `/// <what the test holds>`, `///`, `/// Scenario: <what is set up>`, `///`, `/// Expected behavior:`, `/// - <an outcome>`."
            }
            Self::Python => {
                "Write the doc in three parts, in this order: a first line that says what the test holds, a paragraph that opens with `Scenario:`, and `Expected behavior:` followed by a list of what must come of it, each item on a line that opens with `- `. As the function's docstring: `<what the test holds>`, an empty line, `Scenario: <what is set up>`, an empty line, `Expected behavior:`, `- <an outcome>`."
            }
        }
    }

    /// The lines of the doc of the test `found`, read from `source`; none
    /// when the test has no doc.
    fn doc<'a>(self, matches: &[Match], found: &Match, source: &'a str) -> Option<Vec<&'a str>> {
        let mut docs: Vec<&Match> = matches
            .iter()
            .filter(|doc| doc.is("doc") && doc.item == Some((found.start, found.end)))
            .collect();
        docs.sort_by_key(|doc| doc.start);
        let first = docs.first()?;
        Some(match self {
            Self::Rust => docs
                .iter()
                .map(|doc| slice(source, doc.start, doc.end).trim_end())
                .map(|line| line.strip_prefix("///").unwrap_or(line))
                .collect(),
            Self::Python => slice(source, first.start, first.end)
                .trim_start_matches(|letter: char| letter.is_ascii_alphabetic())
                .trim_matches(['"', '\''])
                .lines()
                .collect(),
        })
    }
}

/// Returns a finding for each test of the file at `path` whose doc lacks a
/// part, from the matches of the file and its text as the tree spells it.
#[must_use]
pub fn findings(path: &str, matches: &[Match], source: &str, language: Language) -> Vec<Finding> {
    test::tests(matches)
        .iter()
        .filter_map(|test| {
            let message = match language.doc(matches, test.found, source) {
                None => format!(
                    "The test `{}` has no doc, so nothing states its scenario or what it expects.",
                    test.name
                ),
                Some(lines) => said(&test.name, &lacks(&lines))?,
            };
            Some(Finding::new(
                LINT,
                path,
                test.found.line,
                &message,
                language.fix(),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests;
