// SPDX-License-Identifier: MIT OR Apache-2.0
//! The types of the cache on disk: the caches of a folder, and the cache
//! of one tree's place.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use facts::{ContentId, Extractor};
use ports::{Cache, Caches, Kept, Place, Stamp, Stored, TreePath};

use super::folder::{NEWEST, PACK, TAG, TAGGED, named, of_facts};
use super::pack::{Content, Pack, written};
use super::prune::{DAY, pruned};
use super::written::whole;

/// Gives the cache of each tree's place from one folder: a folder for each
/// codec's major and extractor, a folder in it for each repository, and in
/// that a pack for each tree, with the name of the repository's newest.
///
/// A tree's pack is read whole when its cache is given. A tree that has
/// none, or whose pack cannot be read, starts from the facts of its
/// repository's newest pack, by content id alone. A run's write is a whole
/// pack, renamed over the old, and names the tree as its repository's
/// newest; once a day at most, it removes what no run kept for 30 days.
#[derive(Clone, Debug)]
pub struct DiskCaches {
    /// The folder, where one is known.
    root: Option<PathBuf>,
    /// When the run began, by the system's clock.
    begun: SystemTime,
}

impl DiskCaches {
    /// Returns the caches in `root` for a run that began at `begun`: none
    /// where no folder is known, which give nothing and write nothing.
    #[must_use]
    pub const fn new(root: Option<PathBuf>, begun: SystemTime) -> Self {
        Self { root, begun }
    }
}

impl Caches for DiskCaches {
    type Cache = DiskCache;

    fn at(&self, place: &Place, extractor: Extractor) -> DiskCache {
        let root = self.root.clone();
        let folder = root
            .as_ref()
            .map(|root| of_facts(root, extractor).join(named(&place.repository)));
        let tree = named(&place.tree);
        let own = folder
            .as_ref()
            .and_then(|folder| read(&folder.join(format!("{tree}{PACK}"))));
        let seeded = own.is_none();
        let read = own
            .or_else(|| newest(folder.as_deref()?).map(Pack::without_paths))
            .unwrap_or_default();
        DiskCache {
            root,
            folder,
            tree,
            read,
            seeded,
            begun: self.begun,
            kept: Mutex::default(),
        }
    }
}

/// Returns the pack at `place`, or none where it cannot be read.
fn read(place: &Path) -> Option<Pack> {
    Pack::read(fs::read(place).ok()?)
}

/// Returns the newest pack of the repository whose folder is `folder`.
fn newest(folder: &Path) -> Option<Pack> {
    let name = fs::read_to_string(folder.join(NEWEST)).ok()?;
    let named = name.len() == 32 && name.bytes().all(|byte| byte.is_ascii_hexdigit());
    named
        .then(|| read(&folder.join(format!("{name}{PACK}"))))
        .flatten()
}

/// Holds what a run keeps: facts by content id, those that it made or none
/// for those kept as read, and each path with its content id and stamp.
#[derive(Debug, Default)]
struct Held {
    /// The facts kept, by content id.
    facts: BTreeMap<Content, Option<Vec<u8>>>,
    /// Each path kept.
    paths: BTreeMap<Vec<u8>, (Content, Option<Stamp>)>,
}

/// Is the cache on disk of one tree's place: its pack as read, and what
/// this run keeps for the next.
///
/// A stamp is trusted only where the file's bytes and record were last
/// changed before the run that kept it began, so that a file written
/// again within one tick of the clock of the stamp's system is read anew.
#[derive(Debug)]
pub struct DiskCache {
    /// The cache's folder, where one is known.
    root: Option<PathBuf>,
    /// The folder of the tree's repository, for its extractor.
    folder: Option<PathBuf>,
    /// The name of the tree's pack, without its ending.
    tree: String,
    /// What was read: the tree's pack, or its repository's newest with no
    /// path, or nothing.
    read: Pack,
    /// Whether the tree had no pack that could be read.
    seeded: bool,
    /// When the run began.
    begun: SystemTime,
    /// What this run keeps.
    kept: Mutex<Held>,
}

impl DiskCache {
    /// Returns whether `stamp`, kept as `kept`, is trusted.
    fn trusted(&self, kept: Option<Stamp>, stamp: &Stamp) -> bool {
        kept.as_ref() == Some(stamp)
            && stamp.modified < self.read.begun
            && stamp.changed < self.read.begun
    }

    /// Returns whether what was kept is what was read, and every stamp kept
    /// is trusted, so that writing would change nothing.
    fn unchanged(&self, held: &Held) -> bool {
        let (facts, paths) = self.read.sizes();
        !self.seeded
            && (held.facts.len(), held.paths.len()) == (facts, paths)
            && held
                .facts
                .keys()
                .all(|content| self.read.facts(content).is_some())
            && held.paths.iter().all(|(path, (content, stamp))| {
                self.read.path(path).is_some_and(|(kept, was)| {
                    kept == *content
                        && ((stamp.is_none() && was.is_none())
                            || stamp.as_ref().is_some_and(|stamp| self.trusted(was, stamp)))
                })
            })
    }
}

/// Returns `time` in nanoseconds since the Unix epoch: naught before it.
fn nanoseconds(time: SystemTime) -> i128 {
    time.duration_since(UNIX_EPOCH).map_or(0, |since| {
        i128::try_from(since.as_nanos()).unwrap_or(i128::MAX)
    })
}

impl Cache for DiskCache {
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]> {
        let (content, kept) = self.read.path(path.as_bytes())?;
        self.trusted(kept, stamp)
            .then(|| self.read.facts(&content))
            .flatten()
    }

    fn by_content(&self, content: &ContentId) -> Option<&[u8]> {
        self.read.facts(content.bytes())
    }

    fn keep(&self, path: &TreePath, stamp: Option<Stamp>, content: ContentId, facts: Kept) {
        let content = *content.bytes();
        let made = match facts {
            Kept::AsRead if self.read.facts(&content).is_none() => return,
            Kept::AsRead => None,
            Kept::Made(bytes) => Some(bytes),
        };
        if let Ok(mut held) = self.kept.lock() {
            held.facts.insert(content, made);
            held.paths
                .insert(path.as_bytes().to_vec(), (content, stamp));
        }
    }

    fn write(self) -> Stored {
        let (Some(root), Some(folder)) = (&self.root, &self.folder) else {
            return Stored::NotWritten("no folder is known for the cache".to_owned());
        };
        let Ok(held) = self.kept.lock() else {
            return Stored::NotWritten("a thread stopped while it kept facts".to_owned());
        };
        let own = folder.join(format!("{}{PACK}", self.tree));
        let stored = if self.unchanged(&held) {
            refreshed(&own, self.begun);
            Stored::Unchanged
        } else {
            let facts: BTreeMap<Content, &[u8]> = held
                .facts
                .iter()
                .filter_map(|(content, made)| {
                    Some((
                        *content,
                        made.as_deref().or_else(|| self.read.facts(content))?,
                    ))
                })
                .collect();
            let Some(bytes) = written(nanoseconds(self.begun), &facts, &held.paths) else {
                return Stored::NotWritten("the pack holds more than a pack can count".to_owned());
            };
            let tag = root.join(TAG);
            let done = whole(&own, &bytes)
                .and_then(|()| whole(&folder.join(NEWEST), self.tree.as_bytes()))
                .and_then(|()| {
                    if tag.exists() {
                        Ok(())
                    } else {
                        whole(&tag, TAGGED.as_bytes())
                    }
                });
            match done {
                Ok(()) => Stored::Written,
                Err(why) => return Stored::NotWritten(why),
            }
        };
        pruned(root, self.begun);
        stored
    }
}

/// Sets the time of the pack at `own` to `begun` where it is older than a
/// day, so that a pack that runs read and never rewrite is not pruned.
fn refreshed(own: &Path, begun: SystemTime) {
    let old = fs::metadata(own)
        .and_then(|metadata| metadata.modified())
        .is_ok_and(|modified| modified + DAY < begun);
    if old {
        let _ = fs::File::options()
            .write(true)
            .open(own)
            .and_then(|file| file.set_modified(begun));
    }
}
