// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparer: the engine's answers held against the oracle's, and the outcome, one of three.
//!
//! The taxonomy is [`Outcome`], a closed sum: equal, an explained
//! superset, and unexplained; [`Failure`] says why a comparison gives none,
//! and [`compare`] compares two sides.

mod explanations;
mod grain;
mod judge;
mod outcome;
mod sides;

#[cfg(test)]
mod tests;

pub use judge::compare;
pub use outcome::{Comparison, Difference, Explained, Failed, Failure, Outcome, Side};
