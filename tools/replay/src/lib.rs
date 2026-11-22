// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparers that hold the engine's answers against recorded ones: the verdicts of import-linter against a file of records.
//!
//! Each side is read into one form, [`Answers`]: for each commit, each
//! rule's verdict and the fingerprints of its breaches, or that the side
//! failed there. [`import_linter`] reads the oracle's verdicts, and
//! [`records`] a file of records of `docs/spec/record.md`, the engine's;
//! [`explained`] reads the explanations that a person gives for what the
//! engine finds beyond the oracle. [`compare`](mod@compare) judges the two sides on the
//! commits that both hold, and its [`Outcome`] is one of three: equal, an
//! explained superset, or unexplained. [`command`] reads the command line,
//! the files and the comparison into what the program prints and its exit.
//!
//! | Exit | Meaning |
//! |---|---|
//! | `0` | equal, or an explained superset |
//! | `1` | unexplained: each difference on standard output, one a line |
//! | `2` | the comparer failed: a file it cannot read, a side that failed, or nothing to compare; one line on standard error |

pub mod answers;
pub mod command;
pub mod compare;
pub mod explained;
pub mod import_linter;
pub mod records;

pub use answers::{Answer, Answers, Commit, Judged, Unread};
pub use compare::{Comparison, Difference, Explained, Failure, Outcome, compare};
