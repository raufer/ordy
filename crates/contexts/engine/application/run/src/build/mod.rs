// SPDX-License-Identifier: MIT OR Apache-2.0
//! The build of a graph, from a tree of files to what its codebase says: which entries are the codebase's files and which are left out, and each file's facts.
//!
//! `read.rs` reads a tree with a parser into the codebase as read.

mod read;

#[cfg(test)]
mod tests;

pub(crate) use read::{AsRead, read};
