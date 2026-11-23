// SPDX-License-Identifier: MIT OR Apache-2.0
//! The build of a graph, from a tree of files to its profile: which entries are the codebase's files and which are left out, each file's facts and kind, the frozen graph, and what it holds.
//!
//! `read.rs` reads a tree with a parser into the codebase as read,
//! `kind.rs` a file's kind from its path, `link.rs` the codebase's roots
//! and the codebase linked under them into a frozen graph, and `profiled.rs` the profile of
//! that graph.

mod kind;
mod link;
mod profiled;
mod read;

#[cfg(test)]
mod tests;

pub(crate) use link::{linked, rooted};
pub(crate) use profiled::profiled;
pub(crate) use read::read;
