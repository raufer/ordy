// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile in the engine's own words: how many files of each kind a graph holds, its cycles at import, and what was not read.
//!
//! `cycle.rs` holds one cycle, and `answer.rs` the profile with the
//! revision that it was read from, its counts of files and what is unread,
//! and how a profile counts.
//! Each holds its own order, so that no profile depends on the order that
//! it was made in.

mod answer;
mod cycle;

#[cfg(test)]
mod tests;

pub(crate) use answer::counted;
pub use answer::{Files, LeftOut, Profile, Unread};
pub use cycle::Cycle;
