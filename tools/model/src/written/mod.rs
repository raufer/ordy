// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written, read into its edges: which of a tree's entries are its files, how its roots are found, each file's kind and its module name, the file that a dotted name gives, and what each import names, and the line that each edge keeps (1.7 to 1.32 and 2.18 to 2.53 of `docs/spec/graph.md`).
//!
//! `tree.rs` reads a tree's entries into the codebase's files and what is
//! left out, and `tree/links.rs` holds the reading of a tree through its links (1.33 to 1.66), which the codebase's reading does not ask; `stated.rs` reads what a project's file states of its roots,
//! its tables given as the values of `value.rs`, with what stands beside
//! it, of `beside.rs`;
//! `roots.rs` finds its roots, given, stated or inferred;
//! `kind.rs` reads a file's kind, source or test, from its path;
//! `codebase.rs` holds a [`Codebase`]: its files, what is found of its roots,
//! and each [`Import`] as its statement writes it; `names.rs` a file's
//! module name and its package; `order.rs` a file's search order; `lookup.rs`
//! what a dotted name gives a file, part by part, in that order and by what
//! each part is there; `certainty.rs`
//! whether an edge to a module that a package's file may make is certain;
//! `borne.rs` the names that several files bear; `read.rs` the codebase as read, [`AsRead`]: the edges between files, the edges
//! into external packages, and each file's missing imports, each with the line that it keeps. Nothing here reads a file's text: an
//! import is given as written, with the hop word of where its statement
//! stands and the line on which it starts.

mod beside;
mod borne;
mod certainty;
mod codebase;
mod kind;
mod lookup;
mod names;
mod order;
mod read;
mod roots;
mod stated;
mod tree;
mod value;

#[cfg(test)]
mod tests;

pub use beside::Beside;
pub use borne::{Borne, Way};
pub use codebase::{Codebase, Import, Imported, Origin, TOP};
pub use kind::kind;
pub use lookup::{Given, Looked, look_up};
pub use names::{KEYWORDS, module_name, package, writable};
pub use read::{AsRead, Entering, External, Missing, PARENT_PACKAGE, Statement, Writing, read};
pub use roots::{
    Dropped, Found, Passed, Project, Root, Rooted, Source, StatedRoot, States, Unfound, Why, roots,
};
pub use stated::{Reading, stated};
pub use tree::{Entry, Held, Left, NotATree, NotThrough, Stands, Through, held, through};
pub use value::Value;
