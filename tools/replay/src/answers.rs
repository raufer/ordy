// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers of one side, in one form: for each commit, each rule's verdict, the fingerprints of its breaches and the proofs listed for them, or that the side failed there.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use formats::Verdict;

/// One proof that a side lists for a breach, as 8.13 to 8.16 of `docs/spec/record.md` compare it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Proof {
    /// One import: the module that the import stands in, then the module that it names.
    Direct(Vec<String>),
    /// A chain of two imports or more, by how many it holds.
    Chain(usize),
    /// Hops that are no chain between the breach's two names, which only a record can hold.
    Broken,
}

impl Proof {
    /// Returns how many imports the proof holds, or none for hops that are no chain.
    #[must_use]
    pub const fn length(&self) -> Option<usize> {
        match self {
            Self::Direct(_) => Some(1),
            Self::Chain(imports) => Some(*imports),
            Self::Broken => None,
        }
    }
}

/// What one side judged of one rule at one commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// The rule's verdict.
    pub verdict: Verdict,
    /// The fingerprint of each breach that the side found of the rule: for an oracle, the pair of modules that its rule names; for the records, each finding's names, read as modules.
    pub breaches: BTreeSet<Vec<String>>,
    /// The proofs that the side lists, by the breach that they prove: an oracle's direct imports and chains of a pair, and the chain of each finding of the records. A breach with no proof listed has no entry.
    pub proofs: BTreeMap<Vec<String>, BTreeSet<Proof>>,
    /// The breaches, among `breaches`, whose finding names its member otherwise than by a file's path, by a unit's name or a dotted name, so that its one chain cannot carry every direct import of the member's files. An oracle's are none.
    pub units: BTreeSet<Vec<String>>,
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

/// Returns whether the module `name` is the module `of` or one beneath it: `of`, then a `.`, then more.
pub(crate) fn within(name: &str, of: &str) -> bool {
    name.strip_prefix(of)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// Returns whether the fingerprint `names` stands under `pair`, as 8.10 of `docs/spec/record.md` states: it holds as many names, and each is the pair's module at its place or a module beneath it.
#[must_use]
pub fn under(names: &[String], pair: &[String]) -> bool {
    names.len() == pair.len() && names.iter().zip(pair).all(|(name, of)| within(name, of))
}

/// Returns each line of `text` that holds something, with its number from 1.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .filter(|(_, line)| !line.trim().is_empty())
}
