// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking: a codebase as written, read into the content of a graph (1.7 to 1.11 and 2.18 to 2.53 of `docs/spec/graph.md`).
//!
//! `codebase.rs` holds what is linked, a [`Codebase`]: its files, each
//! with its kind and its facts, and what is found of its roots;
//! `names.rs` a file's name under a root, its module name and its
//! package; `order.rs` each file's search order; `lookup.rs` what each
//! folder holds and what a part is in the places where it is looked up;
//! `walk.rs` what a
//! dotted name gives a file, part by part, and every name that gives
//! something; `hop.rs` the hop word of where a statement stands, and
//! `lazy.rs` the modules that a file lists as lazy; `statement.rs` what
//! one import names, in each of its readings; `makes.rs` the names that
//! a file makes at its top level; `read.rs` the whole codebase read into
//! a [`Builder`](crate::Builder), each edge with its statement's line.
//! Nothing here reads a file or a
//! clock, and the one setting of a run, its lazy mode, is given with the
//! codebase: the same codebase gives the same content.

mod codebase;
mod hop;
mod lazy;
mod lookup;
mod makes;
mod names;
mod order;
mod read;
mod statement;
mod walk;

#[cfg(test)]
mod tests;

pub use codebase::{Codebase, LazyMode, TOP, Written};
pub use read::{IMPORT_STATEMENT, PARENT_PACKAGE, Twice, link};
