// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile in the engine's own words: how many files of each kind a graph holds, its cycles at import, and what was not read.
//!
//! `cycle.rs` holds one cycle, `revision.rs` which state of the files was
//! read, and `answer.rs` the profile with its counts of files and what is
//! unread. Each holds its own order, so that no profile depends on the
//! order that it was made in.

mod answer;
mod cycle;
mod revision;

#[cfg(test)]
mod tests;

pub use answer::{Files, Profile, Unread};
pub use cycle::Cycle;
pub use revision::Revision;
