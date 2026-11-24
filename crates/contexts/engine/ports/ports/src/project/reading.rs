// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states of its roots, as an adapter reads it.

/// Names what a project's `pyproject.toml` states of its roots (1.29 to 1.31 of `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// These folders, each a path from the tree's top, in their order.
    Roots(Vec<String>),
    /// Nothing that is read: the project's root is inferred.
    Nothing,
    /// A form that this version does not read: the project's root is
    /// inferred, and an answer says that the file was not read for its
    /// roots.
    NotRead,
    /// The file cannot be read, for this reason, in the words of what
    /// refused it: the project's roots are not known.
    Unread(String),
}
