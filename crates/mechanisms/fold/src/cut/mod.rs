// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a value is cut: at a separator, and between two places.
//!
//! `at.rs` holds the cut at a separator; `slice.rs` the cut between two
//! places; `mirror.rs` a value with every string turned around, by which a
//! cut from the end is the same cut from the start.

mod at;
mod mirror;
mod slice;

#[cfg(test)]
mod tests;

pub use at::{Absent, At, Keep};
pub use slice::Edge;
