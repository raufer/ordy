// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a cache: what stands for the cache on disk in
//! tests.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use facts::{ContentId, Extractor};

use super::graph::GraphKey;
use super::kept::{Kept, Stored};
use super::port::{Cache, Caches};
use crate::tree::{Place, Stamp, TreePath, nanoseconds};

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
    /// What was kept of each place, for each extractor, with the start of
    /// the run that wrote it.
    places: BTreeMap<(Place, Extractor), (Held, i128)>,
    /// The tree of each repository that was written last, for each
    /// extractor.
    last: BTreeMap<(PathBuf, Extractor), PathBuf>,
    /// The graph that each place's last run kept, with its key.
    graphs: BTreeMap<Place, (GraphKey, Vec<u8>)>,
    /// The memory of its folders that each place's last run kept, for
    /// each extractor.
    folders: BTreeMap<(Place, Extractor), Vec<u8>>,
}

/// Holds the caches of every place in memory: what a test states that
/// earlier runs kept, each file's facts, each place's graph and the memory
/// of its folders.
///
/// Its clones share one store, so a run's write is read by the next run
/// that a clone gives a cache to. A place that no run wrote starts from
/// the facts of the tree of its repository that was written last, the
/// newest, with no stamp. A stamp is trusted as the port says, between
/// the start of the run that kept it and that of the run that asks.
#[derive(Clone, Debug)]
pub struct MemoryCaches {
    /// What every place's last write kept.
    store: Arc<Mutex<Store>>,
    /// The start of the run that these caches are given to, in
    /// nanoseconds since the Unix epoch.
    begun: i128,
}

impl Default for MemoryCaches {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryCaches {
    /// Returns caches that hold nothing, for runs that begin after every
    /// stamp that a test gives, so that each stamp they keep is trusted.
    #[must_use]
    pub fn new() -> Self {
        Self {
            store: Arc::default(),
            begun: i128::MAX,
        }
    }

    /// Returns these caches, sharing their store, for a run that began at
    /// `begun`.
    #[must_use]
    pub fn begun_at(&self, begun: SystemTime) -> Self {
        Self {
            store: Arc::clone(&self.store),
            begun: nanoseconds(begun),
        }
    }
}

impl Caches for MemoryCaches {
    type Cache = MemoryCache;

    fn at(&self, place: &Place, extractor: Extractor) -> Option<MemoryCache> {
        let (read, written) = self.store.lock().map_or_else(
            |_| (Held::default(), 0),
            |store| match store.places.get(&(place.clone(), extractor)) {
                Some((held, written)) => (held.clone(), *written),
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
                    .map_or_else(
                        || (Held::default(), 0),
                        |(other, _)| {
                            let facts = other.facts.clone();
                            let paths = BTreeMap::new();
                            (Held { facts, paths }, 0)
                        },
                    ),
            },
        );
        Some(MemoryCache {
            place: place.clone(),
            extractor,
            store: Arc::clone(&self.store),
            read,
            written,
            begun: self.begun,
            kept: Mutex::new(Held::default()),
        })
    }

    fn begun(&self) -> i128 {
        self.begun
    }

    fn graph(&self, place: &Place, key: &GraphKey) -> Option<Vec<u8>> {
        let store = self.store.lock().ok()?;
        let (kept, graph) = store.graphs.get(place)?;
        (kept == key).then(|| graph.clone())
    }

    fn keep_graph(&self, place: &Place, key: &GraphKey, graph: &[u8]) -> Stored {
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        store.graphs.insert(place.clone(), (*key, graph.to_vec()));
        Stored::Written
    }

    fn folders(&self, place: &Place, extractor: Extractor) -> Option<Vec<u8>> {
        let store = self.store.lock().ok()?;
        store.folders.get(&(place.clone(), extractor)).cloned()
    }

    fn keep_folders(&self, place: &Place, extractor: Extractor, folders: &[u8]) -> Stored {
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        store
            .folders
            .insert((place.clone(), extractor), folders.to_vec());
        Stored::Written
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
    /// The start of the run that wrote what was read.
    written: i128,
    /// The start of this run.
    begun: i128,
    /// What this run keeps.
    kept: Mutex<Held>,
}

impl Cache for MemoryCache {
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]> {
        match self.read.paths.get(path) {
            Some((Some(kept), content)) if kept == stamp && self.trusted(stamp) => {
                self.by_content(content)
            }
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
        let (written, begun) = (self.written, self.begun);
        let settled = kept.paths.values().all(|(stamp, _)| {
            stamp
                .as_ref()
                .is_none_or(|stamp| stamp.settled(written, begun))
        });
        if kept == self.read && settled {
            return Stored::Unchanged;
        }
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        let (repository, tree) = (self.place.repository.clone(), self.place.tree.clone());
        store
            .places
            .insert((self.place, self.extractor), (kept, self.begun));
        store.last.insert((repository, self.extractor), tree);
        Stored::Written
    }
}

impl MemoryCache {
    /// Returns whether a stamp kept by the run that wrote what was read is
    /// trusted by this one.
    const fn trusted(&self, stamp: &Stamp) -> bool {
        stamp.settled(self.written, self.begun)
    }
}
