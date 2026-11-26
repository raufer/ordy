// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states of its roots, as an adapter reads it.

/// Names what a project's `pyproject.toml` states of its roots (1.29 to 1.31 of `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// These folders, each a path from the tree's top, in their order, and
    /// what becomes of one under which no file of the codebase stands.
    Roots(Vec<String>, Empty),
    /// Nothing that is read: the project's root is inferred.
    Nothing,
    /// A form that this version does not read: the project is passed
    /// over, and its root inferred (1.19).
    NotRead,
    /// The file is invalid, for this why, in the words of what read it:
    /// the project is passed over, and its root inferred (1.19, 1.30).
    Invalid(String),
}

/// Names what becomes of a root that a project's file states and under which no file of the codebase stands, as the project's build does with that folder (1.19 of `docs/spec/graph.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Empty {
    /// It is dropped where another stated root is taken, and the project keeps its others: the build gives it no module and builds the others, as setuptools' `where` and hatchling's keys are built; where none is taken, the project is passed over (1.19, 1.25, 1.26).
    Dropped,
    /// The project is passed over, as every key but setuptools' `where` and hatchling's has it: its build refuses such a folder, or the key states one root alone (1.25, 1.27, 1.28).
    PassesOver,
}
