// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the checks of a cache keep: the places of trees, and files, each
//! with its path, its stamp, its content id and its facts.

use std::path::PathBuf;

use facts::{ContentId, Extractor};
use ports::{Cache, Caches, Kept, Place, Stamp, TreePath};

/// The extractor whose facts the checks keep.
pub const EXTRACTOR: Extractor = Extractor::new(4);

/// Another extractor, whose facts are kept apart.
pub(super) const OTHER_EXTRACTOR: Extractor = Extractor::new(5);

/// Returns the place of the tree `tree` of the repository `repository`.
pub(super) fn place(repository: &str, tree: &str) -> Place {
    Place {
        repository: PathBuf::from(repository),
        tree: PathBuf::from(tree),
    }
}

/// Returns the cache of `place` that `caches` gives for `extractor`.
///
/// # Panics
///
/// Where `caches` gives none: a cache that the check is given keeps.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn opened<C: Caches>(caches: &C, place: &Place, extractor: Extractor) -> C::Cache {
    match caches.at(place, extractor) {
        Some(cache) => cache,
        None => panic!("caches that a check is given give a cache of every place"),
    }
}

/// Holds a file as a run keeps it: its path, its stamp, the content id of
/// its bytes and its facts, as bytes that a cache keeps as given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct File {
    /// Its path.
    pub(super) path: TreePath,
    /// Its stamp.
    pub(super) stamp: Stamp,
    /// The content id of its bytes.
    pub(super) content: ContentId,
    /// Its facts.
    pub(super) facts: Vec<u8>,
}

/// Returns the file numbered `number`: its path, bytes and stamp are its
/// own, and its stamp tells of a change long before any cache is written.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn file(number: u64) -> File {
    let path = match TreePath::new(format!("pkg/m{number}.py")) {
        Ok(path) => path,
        Err(refused) => panic!("a check's own path is a path: {refused}"),
    };
    File {
        path,
        stamp: stamp(number, 0),
        content: ContentId::of(format!("x = {number}\n").as_bytes()),
        facts: format!("the facts of file {number}").into_bytes(),
    }
}

/// Returns the stamp of the file numbered `number`, at its `edit`th
/// change: a second of the year 2001 for each.
pub(super) fn stamp(number: u64, edit: u64) -> Stamp {
    let nanoseconds = i128::from(1_000_000_000 + number * 10 + edit) * 1_000_000_000;
    Stamp {
        size: 6 + number,
        modified: nanoseconds,
        changed: nanoseconds,
        device: 1,
        record: 100 + number,
        mode: 0o100_644,
    }
}

/// Keeps `file`'s own facts in `cache`, with its stamp.
pub(super) fn keep_made(cache: &impl Cache, file: &File) {
    let facts = Kept::Made(file.facts.clone());
    cache.keep(&file.path, Some(file.stamp), file.content, facts);
}

/// Keeps `file`'s own facts in `cache`, with no stamp.
pub(super) fn keep_unstamped(cache: &impl Cache, file: &File) {
    let facts = Kept::Made(file.facts.clone());
    cache.keep(&file.path, None, file.content, facts);
}

/// Keeps `file`'s facts as `cache` gave them, with its stamp.
pub(super) fn keep_as_read(cache: &impl Cache, file: &File) {
    cache.keep(&file.path, Some(file.stamp), file.content, Kept::AsRead);
}

/// Returns whether `cache` gives nothing for `file`, by its stamp or by
/// its content id.
pub(super) fn gives_nothing(cache: &impl Cache, file: &File) -> bool {
    cache.by_stamp(&file.path, &file.stamp).is_none() && cache.by_content(&file.content).is_none()
}

/// Returns whether `cache` gives `file`'s facts by its stamp and by its
/// content id.
pub(super) fn gives(cache: &impl Cache, file: &File) -> bool {
    cache.by_stamp(&file.path, &file.stamp) == Some(file.facts.as_slice())
        && cache.by_content(&file.content) == Some(file.facts.as_slice())
}
