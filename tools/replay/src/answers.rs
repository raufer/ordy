// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers of one side, in one form: for each commit, each rule's verdict and the fingerprints of its breaches, or that the side failed there.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use formats::Verdict;

/// What one side judged of one rule at one commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// The rule's verdict.
    pub verdict: Verdict,
    /// The fingerprint of each breach that the side found of the rule.
    pub breaches: BTreeSet<Vec<String>>,
    /// Whether the side says that the rule is acyclic, whose breach is a pair of two members in no direction: each pair is then compared with its two names in the order of 2.1 of `docs/spec/rules.md`.
    pub acyclic: bool,
}

/// What one side answered for one rule at one commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The side judged the rule, or said that it could not.
    Judged(Judged),
    /// The side failed on the rule, as its own words say.
    Failed(String),
}

/// What one side answered at one commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Commit {
    /// Each rule's answer, by its id.
    Answered(BTreeMap<String, Answer>),
    /// The side failed at the commit, as its own words say.
    Failed(String),
}

/// What one side answered: each commit that it answered for, by its name.
pub type Answers = BTreeMap<String, Commit>;

/// Why a file was not read: the line, from 1, and a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// The line of the file, from 1, where reading stopped.
    pub line: usize,
    /// What is wrong there, as a full sentence.
    pub why: String,
}

impl Unread {
    /// Returns the refusal of line `line`, for the reason `why`.
    #[must_use]
    pub fn at(line: usize, why: impl Into<String>) -> Self {
        Self {
            line,
            why: why.into(),
        }
    }
}

impl fmt::Display for Unread {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.why)
    }
}

/// Returns each line of `text` that holds something, with its number from 1.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .filter(|(_, line)| !line.trim().is_empty())
}
