// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trait of what reads a project's file.

use super::reading::Reading;

/// Reads a project's `pyproject.toml` into what it states of its roots.
///
/// A reading never fails: a file that cannot be read is
/// [`Reading::Unread`], with why. It is a function of what it is given
/// alone: the same folder, bytes and paths give the same reading.
pub trait Projects {
    /// Returns what the project at `folder` states of its roots, a path
    /// from the tree's top or `.` for the top, read from `file`, the bytes
    /// of its `pyproject.toml`; `paths` are the paths of every file that
    /// the tree holds, from its top, which some readings ask of a file
    /// beside the project's.
    fn reading(&self, folder: &str, file: &[u8], paths: &[String]) -> Reading;
}
