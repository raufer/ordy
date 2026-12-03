// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a cache: what stands for the cache on disk in
//! tests.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use facts::{ContentId, Extractor};

use super::kept::{Kept, Stored};
use super::port::{Cache, Caches};
use crate::tree::{Place, Stamp, TreePath};

/// Holds what was kept of one tree: facts by content id, and each path's
/// stamp, where it was given one, with the content id of its bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    /// The facts kept, as the codec's bytes, by content id.
    facts: BTreeMap<ContentId, Vec<u8>>,
    /// Each path kept, with its stamp and its content id.
    paths: BTreeMap<TreePath, (Option<Stamp>, ContentId)>,
}

/// Holds what every place's last write kept, and which tree of each
/// repository was written last.
#[derive(Debug, Default)]
struct Store {
    /// What was kept of each place, for each extractor.
    places: BTreeMap<(Place, Extractor), Held>,
    /// The tree of each repository that was written last, for each
    /// extractor.
    last: BTreeMap<(PathBuf, Extractor), PathBuf>,
}

/// Holds the caches of every place in memory: what a test states that
/// earlier runs kept.
///
/// Its clones share one store, so a run's write is read by the next run
/// that a clone gives a cache to. A place that no run wrote starts from
/// the facts of the tree of its repository that was written last, the
/// newest, with no stamp.
#[derive(Clone, Debug, Default)]
pub struct MemoryCaches {
    /// What every place's last write kept.
    store: Arc<Mutex<Store>>,
}

impl MemoryCaches {
    /// Returns caches that hold nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Caches for MemoryCaches {
    type Cache = MemoryCache;

    fn at(&self, place: &Place, extractor: Extractor) -> MemoryCache {
        let read = self.store.lock().map_or_else(
            |_| Held::default(),
            |store| match store.places.get(&(place.clone(), extractor)) {
                Some(held) => held.clone(),
                None => store
                    .last
                    .get(&(place.repository.clone(), extractor))
                    .and_then(|tree| {
                        let other = Place {
                            repository: place.repository.clone(),
                            tree: tree.clone(),
                        };
                        store.places.get(&(other, extractor))
                    })
                    .map_or_else(Held::default, |other| Held {
                        facts: other.facts.clone(),
                        paths: BTreeMap::new(),
                    }),
            },
        );
        MemoryCache {
            place: place.clone(),
            extractor,
            store: Arc::clone(&self.store),
            read,
            kept: Mutex::new(Held::default()),
        }
    }
}

/// Is the cache in memory of one place.
#[derive(Debug)]
pub struct MemoryCache {
    /// The place.
    place: Place,
    /// The extractor whose facts it holds.
    extractor: Extractor,
    /// The store that its write goes to.
    store: Arc<Mutex<Store>>,
    /// What an earlier run kept, as read.
    read: Held,
    /// What this run keeps.
    kept: Mutex<Held>,
}

impl Cache for MemoryCache {
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]> {
        match self.read.paths.get(path) {
            Some((Some(kept), content)) if kept == stamp => self.by_content(content),
            Some(_) | None => None,
        }
    }

    fn by_content(&self, content: &ContentId) -> Option<&[u8]> {
        self.read.facts.get(content).map(Vec::as_slice)
    }

    fn keep(&self, path: &TreePath, stamp: Option<Stamp>, content: ContentId, facts: Kept) {
        let bytes = match facts {
            Kept::AsRead => self.read.facts.get(&content).cloned(),
            Kept::Made(bytes) => Some(bytes),
        };
        if let (Some(bytes), Ok(mut kept)) = (bytes, self.kept.lock()) {
            kept.facts.insert(content, bytes);
            kept.paths.insert(path.clone(), (stamp, content));
        }
    }

    fn write(self) -> Stored {
        let Ok(kept) = self.kept.into_inner() else {
            return Stored::NotWritten("a thread stopped while it kept facts".to_owned());
        };
        if kept == self.read {
            return Stored::Unchanged;
        }
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        let (repository, tree) = (self.place.repository.clone(), self.place.tree.clone());
        store.places.insert((self.place, self.extractor), kept);
        store.last.insert((repository, self.extractor), tree);
        Stored::Written
    }
}
