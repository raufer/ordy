// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codebase as read, linked under its roots into a frozen graph, and the roots that a question gives held to its files.

use graph::{BuildError, Codebase, Snapshot, TOP, Written, link};

use super::kind::kind;
use super::read::AsRead;

/// Returns the first of `roots` under which no file of `read` stands, a root being a folder's path from the top, or [`TOP`] for the top itself.
pub(crate) fn empty_root<'roots>(read: &AsRead, roots: &'roots [String]) -> Option<&'roots str> {
    roots.iter().map(String::as_str).find(|root| {
        *root != TOP
            && !read.files.iter().any(|(path, _)| {
                path.strip_prefix(root)
                    .is_some_and(|rest| rest.starts_with('/'))
            })
    })
}

/// Returns the graph of `read` under `roots`, frozen, each file of the kind that its path gives; under the top alone where no root is given.
///
/// # Errors
///
/// The graph's own, when what linking gives makes no graph.
pub(crate) fn linked(read: &AsRead, roots: &[String]) -> Result<Snapshot, BuildError> {
    let files = read
        .files
        .iter()
        .map(|(path, facts)| Written {
            path,
            kind: kind(path),
            facts,
        })
        .collect();
    let roots = if roots.is_empty() {
        vec![TOP]
    } else {
        roots.iter().map(String::as_str).collect()
    };
    link(&Codebase {
        files,
        roots,
        ..Codebase::default()
    })
    .freeze()
}
