// SPDX-License-Identifier: MIT OR Apache-2.0
//! The types of the cache on disk: the caches of a folder, and the cache
//! of one tree's place.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::SystemTime;

use facts::{ContentId, Extractor};
use ports::{Cache, Caches, GraphKey, Kept, Place, Stamp, Stored, TreePath, nanoseconds};

use super::folder::{FOLDERS, GRAPH, NEWEST, PACK, named, repository, repository_made};
use super::graph;
use super::opened::{Found, Opened};
use super::pack::{Content, LARGEST, Pack, written};
use super::prune::pruned;

/// Gives the cache of each tree's place from one folder: a folder for each
/// codec's major and extractor, a folder in it for each repository, and in
/// that a pack for each tree, with the name of the repository's newest.
///
/// A tree's pack is read whole when its cache is given. A tree that has
/// none, or whose pack cannot be read, starts from the facts of its
/// repository's newest pack, by content id alone. A run's write is a whole
/// pack, renamed over the old, and names the tree as its repository's
/// newest; once a day at most, it removes what no run kept for 30 days.
/// Beside each pack, a tree's graph is kept under its key, in a file of
/// its own, read bounded and written whole as a pack is; a graph given
/// refreshes the time of both files once a day, as an unchanged write
/// does, and prunes as a write does, once a day at most. The memory of a
/// tree's folders is kept beside them the same way, as the bytes that the
/// tree gave, and its file's time is refreshed once a day when it is read.
///
/// The folder is the user's own: one that another user owns, or that the
/// group or others may write, is not used, and the run reads and writes
/// no cache, as git reads no repository that is not the user's own, since
/// another user could otherwise plant facts that change the answer, with a
/// seal that anyone computes; and so is each folder in it on the way to a
/// repository's, which is opened through no link. Each is opened once and
/// checked by its handle, and each file is read and written relative to
/// the handle that was checked, so that a folder put in the place of one
/// checked is never used. A relative path is not used. The folders above
/// the cache's own are not checked, as git does not check those above a
/// repository.
/// The folder that it makes holds the tag that marks it as a cache, and a
/// folder that it did not make is never pruned.
#[derive(Clone, Debug)]
pub struct DiskCaches {
    /// The folder, where one is known.
    root: Option<PathBuf>,
    /// When the run began, by the system's clock.
    begun: SystemTime,
}

impl DiskCaches {
    /// Returns the caches in `root` for a run that began at `begun`, which
    /// give no cache where no folder is known.
    #[must_use]
    pub const fn new(root: Option<PathBuf>, begun: SystemTime) -> Self {
        Self { root, begun }
    }
}

impl Caches for DiskCaches {
    type Cache = DiskCache;

    fn at(&self, place: &Place, extractor: Extractor) -> Option<DiskCache> {
        let root = self.root.clone()?;
        let name = named(&place.repository);
        let folder = match repository(&root, extractor, &name) {
            Found::Opened(folder) => Some(folder),
            Found::Absent => None,
            Found::Refused => return None,
        };
        let tree = named(&place.tree);
        let read = folder
            .as_ref()
            .and_then(|folder| {
                read(folder, &format!("{tree}{PACK}"))
                    .or_else(|| newest(folder).map(Pack::without_paths))
            })
            .unwrap_or_default();
        Some(DiskCache {
            root,
            folder,
            repository: (extractor, name),
            tree,
            read,
            begun: self.begun,
            kept: Mutex::default(),
        })
    }

    fn begun(&self) -> i128 {
        nanoseconds(self.begun)
    }

    fn graph(&self, place: &Place, key: &GraphKey) -> Option<Vec<u8>> {
        let root = self.root.as_ref()?;
        let Found::Opened(folder) = repository(root, key.extractor, &named(&place.repository))
        else {
            return None;
        };
        let tree = named(&place.tree);
        let own = format!("{tree}{GRAPH}");
        let graph = graph::read(folder.bounded(&own, LARGEST)?, key)?;
        folder.refreshed(&own, self.begun);
        folder.refreshed(&format!("{tree}{PACK}"), self.begun);
        // A run that takes its graph writes no pack, so it prunes here, once a day at most, as a write does.
        pruned(root, self.begun);
        Some(graph)
    }

    fn keep_graph(&self, place: &Place, key: &GraphKey, graph: &[u8]) -> Stored {
        let Some(root) = self.root.as_ref() else {
            return Stored::NotWritten("no folder of the cache is known".to_owned());
        };
        let bytes = graph::written(key, graph);
        if u64::try_from(bytes.len()).map_or(true, |length| length > LARGEST) {
            return Stored::NotWritten("the graph would be larger than a pack may be".to_owned());
        }
        let own = format!("{}{GRAPH}", named(&place.tree));
        let done = repository_made(root, key.extractor, &named(&place.repository))
            .and_then(|folder| folder.whole(&own, &bytes));
        match done {
            Ok(()) => Stored::Written,
            Err(why) => Stored::NotWritten(why),
        }
    }

    fn folders(&self, place: &Place, extractor: Extractor) -> Option<Vec<u8>> {
        let root = self.root.as_ref()?;
        let Found::Opened(folder) = repository(root, extractor, &named(&place.repository)) else {
            return None;
        };
        let own = format!("{}{FOLDERS}", named(&place.tree));
        let memory = folder.bounded(&own, LARGEST)?;
        folder.refreshed(&own, self.begun);
        Some(memory)
    }

    fn keep_folders(&self, place: &Place, extractor: Extractor, folders: &[u8]) -> Stored {
        let Some(root) = self.root.as_ref() else {
            return Stored::NotWritten("no folder of the cache is known".to_owned());
        };
        if u64::try_from(folders.len()).map_or(true, |length| length > LARGEST) {
            return Stored::NotWritten(
                "the memory of the folders would be larger than a pack may be".to_owned(),
            );
        }
        let own = format!("{}{FOLDERS}", named(&place.tree));
        let done = repository_made(root, extractor, &named(&place.repository))
            .and_then(|folder| folder.whole(&own, folders));
        match done {
            Ok(()) => Stored::Written,
            Err(why) => Stored::NotWritten(why),
        }
    }
}

/// Returns the pack `name` in `folder`, or none where it cannot be read.
fn read(folder: &Opened, name: &str) -> Option<Pack> {
    Pack::read(folder.bounded(name, LARGEST)?)
}

/// Returns the newest pack of the repository whose folder is `folder`.
fn newest(folder: &Opened) -> Option<Pack> {
    let name = folder.bounded(NEWEST, 33)?;
    let named = name.len() == 32 && name.iter().all(u8::is_ascii_hexdigit);
    let name = String::from_utf8(name).ok().filter(|_| named)?;
    read(folder, &format!("{name}{PACK}"))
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
/// A stamp is trusted as the port says: only where the file's bytes and
/// record were last changed two seconds or more before the run that kept
/// it began, and not after this run began, so that a file written again
/// within one tick of the clock of the stamp's system is read anew.
#[derive(Debug)]
pub struct DiskCache {
    /// The cache's folder.
    root: PathBuf,
    /// The folder of the tree's repository, for its extractor, opened,
    /// where it stood when the cache was given.
    folder: Option<Opened>,
    /// The extractor and the name of the tree's repository, by which a
    /// write makes its folder where none stood.
    repository: (Extractor, String),
    /// The name of the tree's pack, without its ending.
    tree: String,
    /// What was read: the tree's pack, or its repository's newest with no
    /// path, or nothing.
    read: Pack,
    /// When the run began.
    begun: SystemTime,
    /// What this run keeps.
    kept: Mutex<Held>,
}

impl DiskCache {
    /// Returns whether `stamp`, kept as `kept`, is trusted.
    fn trusted(&self, kept: Option<Stamp>, stamp: &Stamp) -> bool {
        kept.as_ref() == Some(stamp) && stamp.settled(self.read.begun, nanoseconds(self.begun))
    }

    /// Returns whether what was kept is what was read, and every stamp kept
    /// is trusted, so that writing would change nothing.
    fn unchanged(&self, held: &Held) -> bool {
        let (facts, paths) = self.read.sizes();
        (held.facts.len(), held.paths.len()) == (facts, paths)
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
        let Ok(held) = self.kept.lock() else {
            return Stored::NotWritten("a thread stopped while it kept facts".to_owned());
        };
        let own = format!("{}{PACK}", self.tree);
        let stored = if self.unchanged(&held) {
            if let Some(folder) = &self.folder {
                folder.refreshed(&own, self.begun);
            }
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
                return Stored::NotWritten(
                    "the pack would be larger than a pack may be".to_owned(),
                );
            };
            let (extractor, name) = &self.repository;
            let made;
            let folder = match &self.folder {
                Some(folder) => folder,
                None => match repository_made(&self.root, *extractor, name) {
                    Ok(folder) => {
                        made = folder;
                        &made
                    }
                    Err(why) => return Stored::NotWritten(why),
                },
            };
            let done = folder
                .whole(&own, &bytes)
                .and_then(|()| folder.whole(NEWEST, self.tree.as_bytes()));
            match done {
                Ok(()) => Stored::Written,
                Err(why) => return Stored::NotWritten(why),
            }
        };
        pruned(&self.root, self.begun);
        stored
    }
}
