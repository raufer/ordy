// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a path or a glob names, found among a run of ids: files are numbered in the order of their paths, so the files whose paths begin with a text stand together, and binary search finds them (1.2 and 1.8 to 1.12 of `docs/spec/selector.md`).
//!
//! A path looks at its own file and at the files under it, and a glob at
//! the files whose paths begin with what it writes before its first `*`:
//! the size of that run, and three binary searches at most, each the
//! logarithm of the graph's files, and never every file of the graph.

#[cfg(test)]
use std::cell::Cell;
use std::ops::Range;

use super::path;
use crate::graph::Graph;
use crate::id::{FileId, Id, Role};

#[cfg(test)]
thread_local! {
    /// How many paths of the graph's files the thread has looked at.
    pub(super) static LOOKED: Cell<usize> = const { Cell::new(0) };
}

/// Returns the files of `graph` that `path`, a path or a glob from the top,
/// names, in the order of their paths: a path's own file and the files under
/// it, each found by binary search; or, of the files whose paths begin with
/// what a glob writes before its first `*`, those that it stands for.
pub(super) fn named<R: Role>(graph: &Graph<'_, R>, path: &str) -> Vec<FileId<R>> {
    if !path.contains('*') {
        let own = first(graph, |file| file < path);
        let own = (looked(graph, own) == Some(path)).then_some(own);
        let under = if path.is_empty() {
            0..count(graph)
        } else {
            beginning(graph, &format!("{path}/"))
        };
        return own.into_iter().chain(under).map(FileId::at).collect();
    }
    beginning(graph, start(path))
        .filter(|at| looked(graph, *at).is_some_and(|file| path::names(path, file)))
        .map(FileId::at)
        .collect()
}

/// Returns what every path that `glob` stands for begins with: what it
/// writes before its first `*`, less the `/` before it where all that
/// follows is parts `**`, which may stand for no part, so that the folder's
/// own file is among those that begin so.
fn start(glob: &str) -> &str {
    let (before, after) = glob.split_at(glob.find('*').unwrap_or(glob.len()));
    match before.strip_suffix('/') {
        Some(folder) if after.split('/').all(|part| part == "**") => folder,
        Some(_) | None => before,
    }
}

/// Returns the ids of the files of `graph` whose paths begin with `text`.
fn beginning<R: Role>(graph: &Graph<'_, R>, text: &str) -> Range<u32> {
    let from = first(graph, |path| path < text);
    let after = first(graph, |path| path < text || path.starts_with(text));
    from..after
}

/// Returns the first id of the files of `graph` of whose path `before` does
/// not hold, `before` holding of the paths of a first run of files alone.
fn first<R: Role>(graph: &Graph<'_, R>, before: impl Fn(&str) -> bool) -> u32 {
    let (mut low, mut high) = (0, count(graph));
    while low < high {
        let middle = low + (high - low) / 2;
        if looked(graph, middle).is_some_and(&before) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}

/// Returns how many files `graph` holds.
fn count<R: Role>(graph: &Graph<'_, R>) -> u32 {
    u32::try_from(graph.files().len()).unwrap_or(u32::MAX)
}

/// Returns the path of the file at `at` of `graph`, and counts the look in
/// a test.
fn looked<'bytes, R: Role>(graph: &Graph<'bytes, R>, at: u32) -> Option<&'bytes str> {
    #[cfg(test)]
    LOOKED.with(|looked| looked.set(looked.get() + 1));
    graph.path(FileId::at(at))
}
