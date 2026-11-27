// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states of its roots, as an adapter reads it.

/// Names a root that a project's file states, with the path judged for it (1.29 and 1.32 of `docs/spec/graph.md`).
///
/// A reader gives both and judges neither: whether the codebase holds a
/// file at the path judged, and so whether the root is one, is the
/// graph's to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatedRoot {
    /// The root: the path of a folder from the tree's top, or `.` for the
    /// top.
    pub root: String,
    /// The path judged for it, from the tree's top: the root itself, or a
    /// path under it at which the codebase must hold a file for the root
    /// to be one.
    pub judged: String,
}

impl StatedRoot {
    /// Returns the root `root` as a file states it where the path judged
    /// for it is the root itself.
    #[must_use]
    pub fn itself(root: &str) -> Self {
        Self {
            root: root.to_owned(),
            judged: root.to_owned(),
        }
    }
}

/// Names what a project's `pyproject.toml` states of its roots (1.29 to 1.31 of `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// These roots, each with the path judged for it, in their order.
    Roots(Vec<StatedRoot>),
    /// Nothing that is read: the project's root is inferred.
    Nothing,
    /// A form that this version does not read: the project is passed
    /// over, and its root inferred (1.19).
    NotRead,
    /// The file is invalid, for this why, in the words of what read it:
    /// the project is passed over, and its root inferred (1.19, 1.30).
    Invalid(String),
}
