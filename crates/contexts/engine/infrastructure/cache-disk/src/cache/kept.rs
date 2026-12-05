// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graphs of a repository's fixed revisions: the name of each, and
//! the most that are kept.

use std::fs;

use ports::REVISIONS_KEPT;

use super::folder::{GRAPH, TAG, TAGGED};
use super::opened::{Found, Opened};

/// Returns whether `files` is an id of a revision's files that names a
/// graph: 40 or 64 hexadecimal digits in lower case, as git writes the
/// id of a tree by SHA-1 or by SHA-256.
pub(super) fn files_named(files: &str) -> bool {
    matches!(files.len(), 40 | 64)
        && files
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Returns whether `name` is that of a graph of a fixed revision.
pub(super) fn graph_named(name: &str) -> bool {
    name.strip_suffix(GRAPH).is_some_and(files_named)
}

/// Removes from `kept`, the folder of a repository's graphs of fixed
/// revisions, each graph but the [`REVISIONS_KEPT`] read most recently,
/// by their files' times and then by their names, where the cache's
/// folder `root` holds the cache's tag: only what the cache writes, by
/// its name, and through no link.
pub(super) fn kept_most_recent(root: &std::path::Path, kept: &Opened) {
    let Found::Opened(opened) = Opened::root(root) else {
        return;
    };
    if opened
        .bounded(TAG, 512)
        .is_none_or(|bytes| bytes != TAGGED.as_bytes())
    {
        return;
    }
    let Ok(listed) = fs::read_dir(&kept.path) else {
        return;
    };
    let mut graphs: Vec<(std::time::SystemTime, String)> = listed
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let metadata = fs::symlink_metadata(entry.path()).ok()?;
            (graph_named(&name) && metadata.is_file()).then_some((metadata.modified().ok()?, name))
        })
        .collect();
    graphs.sort_unstable_by(|one, other| other.cmp(one));
    for (_, name) in graphs.into_iter().skip(REVISIONS_KEPT) {
        kept.removed(&name);
    }
}
