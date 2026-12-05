// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's objects, read by their ids on any thread.

use std::sync::{Arc, Mutex};

use gix::objs::{Exists as _, Find as _};
use gix::odb::{HandleArc, Store};

/// How many bytes each reader of the objects keeps of what it unpacked,
/// so that reading a revision's files does not unpack the same bases of
/// their deltas again: 64 MiB.
const UNPACKED: usize = 64 << 20;

/// Holds a repository's objects, read on any thread: one store, and the
/// readers that threads have let go of, each taken by one read at a time.
///
/// The objects are read as they are named, with no object put in the
/// place of another: what the history holds under an id is what is read
/// under it, so that two reads of one id give one answer whatever the
/// repository states.
pub(super) struct Objects {
    /// The store of the objects.
    store: Arc<Store>,
    /// The readers that no read holds now.
    idle: Mutex<Vec<HandleArc>>,
}

impl Objects {
    /// Returns the objects of the folder `folder`, a repository's folder
    /// of objects, named by the hash `hash`.
    ///
    /// # Errors
    ///
    /// The system's error, where the folder cannot be read.
    pub(super) fn at(folder: &std::path::Path, hash: gix::hash::Kind) -> std::io::Result<Self> {
        let options = gix::odb::store::init::Options::default();
        let store = Store::at_opts(folder.to_path_buf(), hash, &mut std::iter::empty(), options)?;
        Ok(Self {
            store: Arc::new(store),
            idle: Mutex::default(),
        })
    }

    /// Returns the kind and the bytes of the object `id`: none where the
    /// repository does not hold it. The empty tree and the empty file are
    /// known by their ids, held or not, as git knows them.
    ///
    /// # Errors
    ///
    /// The library's error, where the object is there and cannot be read.
    pub(super) fn read(
        &self,
        id: &gix::oid,
    ) -> Result<Option<(gix::objs::Kind, Vec<u8>)>, gix::Error> {
        if let Some(kind) = empty(id) {
            return Ok(Some((kind, Vec::new())));
        }
        let reader = self.reader();
        let mut bytes = Vec::new();
        let found = reader
            .try_find(id, &mut bytes)
            .map(|found| found.map(|object| object.kind));
        self.let_go(reader);
        Ok(found?.map(|kind| (kind, bytes)))
    }

    /// Returns whether the repository holds the object `id`, reading none
    /// of its bytes: the empty tree and the empty file are always held.
    pub(super) fn holds(&self, id: &gix::oid) -> bool {
        if empty(id).is_some() {
            return true;
        }
        let reader = self.reader();
        let held = reader.exists(id);
        self.let_go(reader);
        held
    }

    /// Returns a reader that no read holds now, or a new one.
    fn reader(&self) -> HandleArc {
        let taken = self.idle.lock().ok().and_then(|mut idle| idle.pop());
        taken.unwrap_or_else(|| {
            let mut reader = self.store.to_cache_arc();
            reader.set_pack_cache(|| {
                Box::new(gix::odb::pack::cache::lru::MemoryCappedHashmap::new(
                    UNPACKED,
                ))
            });
            reader
        })
    }

    /// Gives `reader` back, for the next read to take.
    fn let_go(&self, reader: HandleArc) {
        if let Ok(mut idle) = self.idle.lock() {
            idle.push(reader);
        }
    }
}

/// Returns the kind of `id` where it is the empty tree or the empty file,
/// which git knows by their ids, held in the repository or not.
fn empty(id: &gix::oid) -> Option<gix::objs::Kind> {
    if id.is_empty_tree() {
        Some(gix::objs::Kind::Tree)
    } else if id.is_empty_blob() {
        Some(gix::objs::Kind::Blob)
    } else {
        None
    }
}
