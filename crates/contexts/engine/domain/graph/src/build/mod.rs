// SPDX-License-Identifier: MIT OR Apache-2.0
//! The builder: what takes a graph's content in any order, and freezes it.
//! `builder.rs` holds the content as it is given; `intern.rs` keeps each
//! text that is given once; `freeze.rs` puts the content in its order,
//! refuses what makes no graph and has the snapshot written, with
//! `names.rs` for what the dotted names give and `outside.rs` for the
//! external packages and the missing imports; `ignored.rs` keeps the
//! missing imports whose file would stand at an ignored path; `error.rs`
//! says what makes no graph.

mod builder;
mod error;
mod freeze;
mod ignored;
mod intern;
mod names;
mod outside;
mod rows;
mod sets;

#[cfg(test)]
mod tests;

pub use builder::{Borne, Builder, Statements, Way};
pub use error::BuildError;
pub use ignored::Ignored;
