// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparer of decisions, as section 10 of `docs/spec/record.md` states it.
//!
//! [`read`] reads the oracle's decisions and a file of decisions' records
//! into one form, each test's path numbered once in [`Paths`];
//! [`explained`] reads the explanations that a person gives for what the
//! records select beyond the oracle; [`compare()`] judges the two sides
//! decision by decision, and its [`Outcome`] is one of three: equal, an
//! explained superset, or unexplained; [`report`] says what the comparer
//! prints of it.

pub mod compare;
pub mod explained;
pub mod outcome;
pub mod paths;
pub mod read;
pub mod report;

#[cfg(test)]
mod tests;

pub use compare::compare;
pub use explained::Explanation;
pub use outcome::{Comparison, Difference, Explained, Failure, Outcome, Recordings};
pub use paths::Paths;
pub use read::{Answer, Change, Oracle, Selected, Side};
