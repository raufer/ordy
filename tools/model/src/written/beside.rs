// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands beside a project's `pyproject.toml`, in the project's own folder, as it is given to the model, which reads no tree (1.31 of `docs/spec/graph.md`).

/// One entry of a project's folder beside its file: a file or a link, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beside {
    /// A file of this name.
    File(String),
    /// A link of this name, which is not read through (1.12).
    Link(String),
}
