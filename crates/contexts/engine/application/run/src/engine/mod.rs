// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine as a run asks it: what answers a question in the engine's own words.
//!
//! `port.rs` holds the trait, `asked.rs` what a question is asked of and
//! why one has no answer, and `memory.rs` the engine in memory, which
//! stands for the engine in tests.

mod asked;
mod memory;
mod port;

#[cfg(test)]
mod tests;

pub use asked::{Asked, Unanswered};
pub use memory::InMemory;
pub use port::Engine;
