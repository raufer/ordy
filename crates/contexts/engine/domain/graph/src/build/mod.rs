// SPDX-License-Identifier: MIT OR Apache-2.0
//! The builder: what takes a graph's content in any order, and freezes it.
//! `builder.rs` holds the content as it is given; `intern.rs` keeps each
//! text that is given once; `freeze.rs` puts the content in its order,
//! refuses what makes no graph and has the snapshot written; `error.rs`
//! says what makes no graph.

mod builder;
mod error;
mod freeze;
mod intern;

#[cfg(test)]
mod tests;

pub use builder::Builder;
pub use error::BuildError;
