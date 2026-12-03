// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's syntax: `depth.rs` says how deep a text nests before the parser
//! reads it, by what `weight.rs` gives each token and each character, save
//! the dots of an import's module names that `dotted.rs` finds, which weigh
//! nothing; `top.rs` finds where its statements at the top start;
//! `parse.rs` reads it under the extractor's one grammar and gives its
//! parse status and its comments; and `pragmas.rs` reads the directives
//! that the comments give.

mod depth;
mod dotted;
mod parse;
mod pragmas;
mod top;
mod weight;

#[cfg(test)]
mod tests;

pub use depth::DEPTH;
pub(crate) use depth::too_deep;
pub(crate) use parse::{fits, parse, stopped, too_long};
pub(crate) use pragmas::pragmas;
