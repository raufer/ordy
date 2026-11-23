// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's syntax: `depth.rs` says how deep a text nests before the parser
//! reads it, by what `weight.rs` gives each token and each character, and
//! `parse.rs` reads it under the extractor's one grammar and gives its
//! parse status.

mod depth;
mod parse;
mod weight;

#[cfg(test)]
mod tests;

pub use depth::DEPTH;
pub(crate) use depth::too_deep;
pub(crate) use parse::{fits, parse, stopped, too_long};
