// SPDX-License-Identifier: MIT OR Apache-2.0
//! How values combine: the join of alternatives, concatenation, a template filled, and a sequence joined by a separator.
//!
//! `join.rs` holds the join; `concat.rs` the concatenation; `fill.rs` the
//! template and the sequence, which are concatenations in a row.

mod concat;
mod fill;
mod join;

#[cfg(test)]
mod tests;

pub use fill::Part;
