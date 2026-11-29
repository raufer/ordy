// SPDX-License-Identifier: MIT OR Apache-2.0
//! Python's own answers, recorded as cases: what Python loads for one import statement of one file of a small tree, on one order of the tree's roots, read from the committed text of `tests/python/`.
//!
//! A tree is small and made on purpose: `grid` makes one for each class of
//! a name held, in each of three places, as nothing, a folder with no
//! `__init__.py`, a module, a regular package or a package that extends
//! its path, and `hand` holds the trees that the grid does not. The
//! recorder, `examples/record.rs`, writes each tree's files as `tree`
//! spells them, puts each question to the interpreter through `tests/python/ask.py`,
//! and writes the answers as `text` writes them; nothing of the text is
//! typed. The text holds what Python said and nothing that the
//! specification reads: `expected` derives, from one answer and the tree,
//! what 2.17 to 2.27 of `docs/spec/graph.md` say that a reading under the
//! roots given in that order gives, by rules of its own that reach nothing
//! of `crate::written` but its types, `bounds` names each recorded
//! answer on which the specification and Python differ by a statement,
//! and `judge` holds a reading to a recorded file: the model's in this
//! crate's tests, and a fast path's in its own.

mod bounds;
mod expected;
mod given;
mod grid;
mod hand;
mod judge;
mod reader;
mod statement;
mod text;
mod tree;

#[cfg(test)]
mod tests;

pub use bounds::{BOUNDS, Bound, States, bound};
pub use expected::{Apart, Gives, apart, expected};
pub use grid::{first, under};
pub use hand::hand;
pub use judge::{Judged, judge};
pub use reader::read;
pub use text::{Answer, Fails, Fault, Question, Recorded, Recording, written};
pub use tree::{Assigned, Text, Tree, families};
