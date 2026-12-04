// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's record as a reader holds it: the change that a run decided, and what it decided of the change's tests.

use crate::{TestedBy, UnnarrowedBy};

/// The version of the format of a decision's record, which every such record carries as `format_version`.
///
/// It is also the number in the name of the format's committed schema.
/// Adding a field never raises it; a change that an older reader would
/// misread does.
pub const DECISION_VERSION: u32 = 0;

/// What a run answers of one change: the change, the recording that it was given, and what it decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// What wrote the record: a program's name and its version.
    pub producer: String,
    /// The revision that the change is measured from.
    pub base: String,
    /// The revision that the change ends at.
    pub commit: String,
    /// Each path that differs between the base and the commit, deleted files among them, once each and in the order of the paths.
    pub changed: Vec<String>,
    /// The recording of what tests read that the run was given, by the name its maker gives it, when it was given one.
    pub recording: Option<String>,
    /// What the run decided.
    pub decided: Decided,
}

/// What a run decided of a change: the test files that it owes, or every test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decided {
    /// The test files that the change owes, each with why it is owed, in the order of their paths; none for a change that owes no test.
    Narrowed(Vec<Tested>),
    /// Every test, with each ground on which the decision could not be narrowed, in the order of their words and then of what they say; one at least.
    Everything(Vec<Unnarrowed>),
}

/// One test file that a change owes, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tested {
    /// The test file's path.
    pub path: String,
    /// Why the change owes it.
    pub by: TestedBy,
    /// The producer's own sentence, which no comparison reads.
    pub says: String,
}

/// One ground on which a decision could not be narrowed: a cause, by its word, and the producer's sentence.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unnarrowed {
    /// What kept the decision from being narrowed.
    pub by: UnnarrowedBy,
    /// The producer's own sentence, which no comparison reads.
    pub says: String,
}
