// SPDX-License-Identifier: MIT OR Apache-2.0
//! The build of a graph, from a tree of files to its profile: which entries are the codebase's files and which are left out, each file's facts and kind, the frozen graph, and what it holds.
//!
//! `read.rs` reads a tree through its links, with a parser, into the codebase as read,
//! each file read ahead by `facts.rs` on the number of threads that `threads.rs` holds,
//! `link.rs` the codebase's roots and the codebase linked under them, each
//! file of the kind that the graph reads from its path, into the content of
//! a graph, and `profiled.rs` the profile of the frozen graph.

mod facts;
mod link;
mod profiled;
mod read;
mod threads;

#[cfg(test)]
mod tests;

pub(crate) use link::{Linked, linked, roots_found};
pub(crate) use profiled::profiled;
#[cfg(test)]
pub(crate) use read::Stated;
pub(crate) use read::{AsRead, NotRead, read};
pub use threads::Threads;
