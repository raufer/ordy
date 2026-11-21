// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every test's doc has its three parts (`TEST-005`): the doc of a test is
//! read as Markdown, by a published parser and never by hand, and a test
//! whose doc lacks a part is a finding at its line.
//!
//! **The rule.** Only the blocks at the top of the doc are judged, in their
//! order:
//!
//! 1. The first block is a paragraph that opens with neither label: the one
//!    sentence that says what holds.
//! 2. A paragraph opens with the label `Scenario:`: what is given and what
//!    is done.
//! 3. A paragraph is the label `Expected behavior:` alone, and the block
//!    after it is a list with at least one item that opens with `- `: what
//!    must come of it. A blank line may stand between the label and its
//!    list; any other block between them is a finding.
//! 4. `Scenario:` stands before `Expected behavior:`.
//!
//! **What is no label and no item:** anything inside a code block, which is
//! a fence of backticks or of tildes, of any length, or an indented block;
//! anything inside a block quote or a list item; a label spelt with other
//! letters, in another case or with a space before its colon; and
//! `Expected behavior:` with text after it on its line.
//!
//! **The doc's text.** Of a Rust test it is its `///` lines, above its
//! attributes or between them and `fn` ([`crate::syntax::rust::DOC`]),
//! without the margin that every line opens with, as rustdoc reads them. Of
//! a Python test it is its docstring ([`crate::syntax::python::DOC`]), as
//! Python's own `inspect.cleandoc` leaves it, so that its indentation is
//! not read as a code block. The blocks are those of `pulldown-cmark`, the
//! parser that reads the hubs.
//!
//! Which functions are tests is said in [`crate::syntax::test`].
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

mod parts;

pub use self::parts::{EXPECTED, Lack, SCENARIO, cleaned, lacks, margined};

use crate::finding::Finding;
use crate::syntax::copy::slice;
use crate::syntax::found::Match;
use crate::syntax::test;

/// The id of a test whose doc lacks a part.
pub const LINT: &str = "TEST-005";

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

    /// The lines of the doc of the test `found`, read from `source` and
    /// without the margin that this language gives them; none when the test
    /// has no doc.
    fn doc(self, matches: &[Match], found: &Match, source: &str) -> Option<Vec<String>> {
        let mut docs: Vec<&Match> = matches
            .iter()
            .filter(|doc| doc.is("doc") && doc.item == Some((found.start, found.end)))
            .collect();
        docs.sort_by_key(|doc| doc.start);
        let first = docs.first()?;
        Some(match self {
            Self::Rust => {
                let lines: Vec<&str> = docs
                    .iter()
                    .map(|doc| slice(source, doc.start, doc.end).trim_end())
                    .map(|line| line.strip_prefix("///").unwrap_or(line))
                    .collect();
                margined(&lines).into_iter().map(str::to_owned).collect()
            }
            Self::Python => cleaned(
                slice(source, first.start, first.end)
                    .trim_start_matches(|letter: char| letter.is_ascii_alphabetic())
                    .trim_matches(['"', '\'']),
            ),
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
                Some(lines) => {
                    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                    said(&test.name, &lacks(&lines))?
                }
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
