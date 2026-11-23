// SPDX-License-Identifier: MIT OR Apache-2.0
//! The library's and the system's failures, said in the trait's words.

use ports::{TreeError, TreePath};

/// Returns the refusal of a read of `what` that failed for `why`, which is
/// the library's or the system's own text.
pub(super) fn unreadable(what: &str, why: &dyn std::fmt::Display) -> TreeError {
    TreeError::Unreadable {
        what: what.to_owned(),
        why: why.to_string(),
    }
}

/// Returns the refusal of a read of the file at `path` of the working tree
/// that failed for `why`.
pub(super) fn file(path: &TreePath, why: &dyn std::fmt::Display) -> TreeError {
    unreadable(&format!("The file `{path}` of the working tree"), why)
}
