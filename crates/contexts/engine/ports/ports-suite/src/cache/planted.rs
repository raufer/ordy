// SPDX-License-Identifier: MIT OR Apache-2.0
//! The caches that lie, each in one way, which the checks' own tests hold
//! them to; with no lie, one keeps as the in-memory form does, and stands
//! for a store that the outside can damage or close to writing.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;

use facts::{ContentId, Extractor};
use ports::{Cache, Caches, Kept, Place, Stamp, Stored, TreePath};

/// Names one way in which a cache lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lie {
    /// It lies in no way.
    None,
    /// It says that it wrote, and keeps nothing.
    ForgetsWrites,
    /// It writes what it read beside what the run kept.
    KeepsWhatWasNotUsed,
    /// It gives the facts kept for a path whatever stamp is asked.
    TrustsAnyStamp,
    /// It gives what the run itself kept.
    ReadsBackItsOwnKeeps,
    /// It says that it wrote when the run kept what it read.
    SaysWrittenWhenUnchanged,
    /// It starts a tree that no run wrote from the newest tree of any
    /// repository.
    SeedsFromAnyRepository,
    /// It keeps every extractor's facts as one.
    IgnoresTheExtractor,
    /// It starts a tree that no run wrote with the stamps of another.
    SeedsStamps,
    /// It starts a tree that no run wrote from the oldest tree of its
    /// repository.
    SeedsFromTheOldest,
    /// It keeps only what the thread that made it keeps.
    KeepsOnlyItsOwnThread,
    /// It reads what was damaged.
    ReadsDamage,
    /// It writes nothing once damaged.
    StaysDamaged,
    /// It says that it wrote when it was closed to writing.
    SaysWrittenWhenClosed,
    /// It drops what was kept when it was closed to writing.
    DropsWhenClosed,
}

/// Holds what was kept of one place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    /// The facts kept, by content id.
    facts: BTreeMap<ContentId, Vec<u8>>,
    /// Each path kept, with its stamp and its content id.
    paths: BTreeMap<TreePath, (Option<Stamp>, ContentId)>,
}

/// Holds every place's last write, in the order written.
#[derive(Debug, Default)]
struct Store {
    /// What was kept of each place, by its repository, tree and extractor.
    places: BTreeMap<(PathBuf, PathBuf, Option<Extractor>), Held>,
    /// The places in the order written, each once, the newest last.
    written: Vec<(PathBuf, PathBuf, Option<Extractor>)>,
}

/// Holds the caches that lie in one way, and whether the store is damaged
/// or closed to writing.
#[derive(Clone, Debug)]
pub(super) struct Planted {
    /// How it lies.
    lie: Lie,
    /// Every place's last write.
    store: Arc<Mutex<Store>>,
    /// Whether what was written is damaged.
    damaged: Arc<AtomicBool>,
    /// Whether the store is closed to writing.
    closed: Arc<AtomicBool>,
}

/// Returns caches that lie as `lie` says.
pub(super) fn planted(lie: Lie) -> Planted {
    Planted {
        lie,
        store: Arc::default(),
        damaged: Arc::default(),
        closed: Arc::default(),
    }
}

impl Planted {
    /// Damages what was written.
    pub(super) fn damage(&self) {
        self.damaged.store(true, Ordering::SeqCst);
    }

    /// Closes the store to writing.
    pub(super) fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }

    /// Returns the key of `place` for `extractor`.
    fn key(&self, place: &Place, extractor: Extractor) -> (PathBuf, PathBuf, Option<Extractor>) {
        let extractor = (self.lie != Lie::IgnoresTheExtractor).then_some(extractor);
        (place.repository.clone(), place.tree.clone(), extractor)
    }

    /// Returns what a run of the place under `key` reads.
    fn read(&self, key: &(PathBuf, PathBuf, Option<Extractor>)) -> Held {
        if self.damaged.load(Ordering::SeqCst) && self.lie != Lie::ReadsDamage {
            return Held::default();
        }
        let Ok(store) = self.store.lock() else {
            return Held::default();
        };
        if let Some(held) = store.places.get(key) {
            return held.clone();
        }
        let ours = |written: &&(PathBuf, PathBuf, Option<Extractor>)| {
            (self.lie == Lie::SeedsFromAnyRepository || written.0 == key.0) && written.2 == key.2
        };
        let mut candidates = store.written.iter().filter(ours);
        let seed = if self.lie == Lie::SeedsFromTheOldest {
            candidates.next()
        } else {
            candidates.next_back()
        };
        let Some(seed) = seed.and_then(|seed| store.places.get(seed)) else {
            return Held::default();
        };
        Held {
            facts: seed.facts.clone(),
            paths: if self.lie == Lie::SeedsStamps {
                seed.paths.clone()
            } else {
                BTreeMap::new()
            },
        }
    }
}

impl Caches for Planted {
    type Cache = PlantedCache;

    fn at(&self, place: &Place, extractor: Extractor) -> PlantedCache {
        let key = self.key(place, extractor);
        PlantedCache {
            read: self.read(&key),
            caches: self.clone(),
            key,
            made_on: std::thread::current().id(),
            kept: Mutex::default(),
        }
    }
}

/// Is the cache of one place, lying as its caches do.
#[derive(Debug)]
pub(super) struct PlantedCache {
    /// The caches that gave it.
    caches: Planted,
    /// Its place's key.
    key: (PathBuf, PathBuf, Option<Extractor>),
    /// What was read.
    read: Held,
    /// The thread that made it.
    made_on: ThreadId,
    /// What this run keeps.
    kept: Mutex<Held>,
}

impl PlantedCache {
    /// Returns the facts kept by this run for `content`, where it reads back
    /// its own keeps.
    fn own(&self, content: &ContentId) -> Option<Vec<u8>> {
        let kept = self.kept.lock().ok()?;
        kept.facts.get(content).cloned()
    }
}

impl Cache for PlantedCache {
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]> {
        match self.read.paths.get(path) {
            Some((Some(kept), content))
                if kept == stamp || self.caches.lie == Lie::TrustsAnyStamp =>
            {
                self.by_content(content)
            }
            Some(_) | None => None,
        }
    }

    fn by_content(&self, content: &ContentId) -> Option<&[u8]> {
        if self.caches.lie == Lie::ReadsBackItsOwnKeeps && self.own(content).is_some() {
            // What the run kept is given back by leaking it, as this lie does.
            return self.own(content).map(|facts| &*facts.leak());
        }
        self.read.facts.get(content).map(Vec::as_slice)
    }

    fn keep(&self, path: &TreePath, stamp: Option<Stamp>, content: ContentId, facts: Kept) {
        if self.caches.lie == Lie::KeepsOnlyItsOwnThread
            && std::thread::current().id() != self.made_on
        {
            return;
        }
        let facts = match facts {
            Kept::AsRead => self.read.facts.get(&content).cloned(),
            Kept::Made(bytes) => Some(bytes),
        };
        if let (Some(facts), Ok(mut kept)) = (facts, self.kept.lock()) {
            kept.facts.insert(content, facts);
            kept.paths.insert(path.clone(), (stamp, content));
        }
    }

    fn write(self) -> Stored {
        let lie = self.caches.lie;
        let Ok(mut kept) = self.kept.into_inner() else {
            return Stored::NotWritten("a thread stopped".to_owned());
        };
        if kept == self.read && lie != Lie::SaysWrittenWhenUnchanged {
            return Stored::Unchanged;
        }
        if self.caches.closed.load(Ordering::SeqCst) {
            if lie == Lie::DropsWhenClosed {
                self.caches
                    .store
                    .lock()
                    .map(|mut store| store.places.clear())
                    .ok();
            }
            if lie == Lie::SaysWrittenWhenClosed {
                return Stored::Written;
            }
            return Stored::NotWritten("the store is closed to writing".to_owned());
        }
        if lie == Lie::ForgetsWrites {
            return Stored::Written;
        }
        if lie == Lie::KeepsWhatWasNotUsed {
            kept.facts.extend(self.read.facts);
            kept.paths.extend(self.read.paths);
        }
        if lie != Lie::StaysDamaged {
            self.caches.damaged.store(false, Ordering::SeqCst);
        }
        let Ok(mut store) = self.caches.store.lock() else {
            return Stored::NotWritten("a run stopped".to_owned());
        };
        store.written.retain(|written| *written != self.key);
        store.written.push(self.key.clone());
        store.places.insert(self.key, kept);
        Stored::Written
    }
}
