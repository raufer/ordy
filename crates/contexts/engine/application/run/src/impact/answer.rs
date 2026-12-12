// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change can reach, and why none is answered, in the engine's own words (`docs/spec/impact.md`).

use crate::question::{Hop, Sure};
use crate::resolve::{BaseAsked, Unresolved};

/// The tests that a change can reach: the head's commit and whether its
/// working tree was read, the base, why the decision is everything, the
/// suite's size, the tests owed, what pulls them, and the files that no
/// test reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impacted {
    /// The head's commit.
    pub commit: String,
    /// Whether the head is the working tree's files over `commit`.
    pub working: bool,
    /// The base.
    pub base: BaseAsked,
    /// Each ground on which every test is owed, one at least.
    pub grounds: Vec<Ground>,
    /// How many test modules the head holds.
    pub suite: usize,
    /// The tests owed at least, in the order of their paths.
    pub tests: Vec<Owed>,
    /// The files that the tests' chains end at, the one that the most end
    /// at first, then by path.
    pub causes: Vec<Cause>,
    /// The file that pulls the most tests, of those of `causes` that the
    /// head holds and that are no test, where one is.
    pub standing: Option<String>,
    /// The Python files that the change touches and no test reaches, test
    /// modules apart, in the order of their paths.
    pub untested: Vec<String>,
    /// The test asked about, where one was.
    pub asked: Option<Sought>,
}

/// Why every test is owed, whatever the graph says (3.2 of
/// `docs/spec/impact.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ground {
    /// No recording of a run is read.
    Unrecorded,
    /// The change touches files that the head does not read whole.
    Unparsed {
        /// Each such file, by its path, in the order of the paths.
        files: Vec<String>,
    },
}

/// A test that the change owes, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owed {
    /// The path of the test module, on the head.
    pub path: String,
    /// Why the change owes it.
    pub why: Owing,
}

/// Why a change owes a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owing {
    /// The change touches the test module itself.
    Changed,
    /// A chain joins the test to a file that can move what it does.
    Reached {
        /// Whether every edge of the chain is certain.
        sure: Sure,
        /// The file that the chain ends at.
        end: End,
        /// How many edges the chain has.
        hops: usize,
    },
}

/// The file that a test's chain ends at, with why it ends there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// The change touches it.
    Touched(String),
    /// The change leaves it alone, and what it loads is no longer the same.
    Moved(String),
    /// The change leaves it alone, and it may load any file.
    LoadsAny(String),
    /// The change leaves it alone, and it may load any file: a call of it
    /// loads a module whose name it does not work out (2.86 of
    /// `docs/spec/graph.md`), the first such call by what is called, as
    /// written, and its line.
    UnresolvedCall {
        /// The path of the file.
        path: String,
        /// What the call calls, as written.
        called: String,
        /// The line that the call starts on.
        line: std::num::NonZeroU32,
    },
}

impl End {
    /// Returns the path of the file.
    #[must_use]
    pub fn path(&self) -> &str {
        match self {
            Self::Touched(path)
            | Self::Moved(path)
            | Self::LoadsAny(path)
            | Self::UnresolvedCall { path, .. } => path,
        }
    }
}

/// A file that the chains of some tests end at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    /// The path of the file.
    pub start: String,
    /// How many tests' chains end at it, or are the file itself.
    pub tests: usize,
}

/// The one test asked about: its path, and its chain where the change owes
/// it by one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sought {
    /// The path of the test module.
    pub path: String,
    /// The hops of its chain, from the test; none where the change does not
    /// owe it, or touches the test itself.
    pub chain: Option<Vec<Hop>>,
}

/// Why a change has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unimpacted {
    /// The folder, the head or the base is refused, as [`Unresolved`] says.
    Unresolved(Unresolved),
    /// The test asked about is given as no one path.
    NoPath {
        /// The byte of the text at which it is refused, counted from 0.
        at: usize,
        /// Why.
        why: String,
    },
    /// No test module of the head stands at the path asked about.
    NoTest {
        /// The path's canonical form.
        selector: String,
        /// The paths of the head's test modules nearest to it, three at
        /// most, the nearest first.
        nearest: Vec<String>,
    },
}

impl From<Unresolved> for Unimpacted {
    fn from(unresolved: Unresolved) -> Self {
        Self::Unresolved(unresolved)
    }
}
