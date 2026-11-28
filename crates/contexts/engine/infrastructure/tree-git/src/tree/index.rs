// SPDX-License-Identifier: MIT OR Apache-2.0
//! A working tree's index, judged by place before the library opens it.
//!
//! The index is the file `index` of the repository's own folder, where
//! git reads it, and no other: the library's own key that names another
//! file for it, `gitoxide.core.indexFile`, which git does not have, is
//! not asked here, and `repository.rs` opens every repository so that
//! the key changes nothing. The index is looked for as `place.rs` says,
//! by a way that starts at the repository's own folder and never leaves
//! it. One that is not there tracks nothing, as for git before anything
//! is added: every file of the working tree is then untracked. One whose
//! way leaves, that the system will not place, that cannot be read or
//! that holds no index refuses the working tree, by the file's name:
//! without the index the tracked files are not known.
//!
//! A split index names a shared index, the file `sharedindex.` and an id
//! in the same folder, where git looks for it. It is judged by the same
//! way before the library is asked, and a refusal about it names it: one
//! that is not there, one whose way leaves, one that the system will not
//! place, one that holds no index, and one that the library's reader
//! fails on, as where its checksum is not the id that the index states.
//! One that itself names a shared index refuses too, and what it names is
//! not looked for: git reads one shared index, and the entries of that
//! file alone, where the library would follow such names to any depth.
//! So every index file that the library opens was judged: these two.
//!
//! A shared index is held to the id by which the index names it, which
//! is the checksum that the shared index states of itself. One that
//! states no checksum, the null one, cannot be held to an id, and
//! refuses by its name, as git stops there: the library would read it
//! whatever id the index names. And an index that names the null id as
//! its shared index has none, as for git: it is read by its own entries
//! alone, which the library, looking for a file of that name, would
//! refuse. Such an index is read so only where each of its entries has
//! a path. An entry with no path is one part of an entry, whose path a
//! shared index holds. Git writes one where a repository states that an
//! index carries no checksum and its index is then split: the shared
//! index is then named by the null id, and the index names that id and
//! holds, with no path, each tracked file or link whose recorded time
//! is not before the index's own, which git takes for one that may have
//! changed unseen; where no tracked path is so, the index holds no
//! entry at all. Git itself then reads the entries with no path as they
//! are. Here an index that holds one refuses the working tree, by the
//! index's name and before any entry is given, whichever entry it is,
//! of a file or of a link, with the marks of a split index or without,
//! with a checksum or without; and one that holds no entry tracks
//! nothing, as for git. The file named by the null id is read in
//! neither case, since nothing holds it to the index. The tests of
//! `tests/it/own/parts.rs` hold each.
//!
//! The index's bytes, and a shared index's, are read here and decoded
//! once each, to learn what they name, before the library is asked. The
//! library is then handed the index by its name in the repository's own
//! folder, beside which it looks for the shared index, as git does,
//! whatever links inside that folder the two ways pass. A checksum that
//! an index states is verified, by the library, and here for an index
//! that is read alone, whatever the configuration states of that: git
//! verifies none when it lists, so an index whose stated checksum is
//! another, one that is cut short, and one with a byte changed are
//! refused here, where git lists by them.
//!
//! No refusal holds a byte of either file, nor the library's words, which
//! may hold one: the reason is the system's own text, or this crate's.

use std::path::{Path, PathBuf};

use gix::hash::{Kind, ObjectId};
use gix::index::decode::Options;
use gix::index::{File, State};
use ports::TreeError;

use super::failure::{in_no_words_of_a_file, unreadable};
use super::place::{Stood, stood};

/// The index's name in the repository's own folder.
const NAME: &str = "index";

/// What opens the refusal of an index.
const INDEX: &str = "The repository's index";

/// What opens the refusal of the shared index of a split index.
const SHARED: &str = "The shared index that the repository's index names";

/// Why a file whose way leaves the repository's own folder refuses.
const LEAVES: &str =
    "the way to it leaves the repository's own folder, and no file reached so is read";

/// Why a file that the library's reader fails on refuses, where the
/// system refused the library nothing.
const UNREAD: &str = "the git library does not read it";

/// Why an index refuses that names the null id as its shared index and
/// holds an entry with no path.
const IN_PARTS: &str = "it names no shared index and holds an entry with no path, which only the entry of a shared index that it replaces makes whole";

/// Returns the index of `repository`, read from the file `index` of the
/// repository's own folder; and an index that tracks nothing, where the
/// way to it ends nowhere.
///
/// # Errors
///
/// [`TreeError::Unreadable`], by the index's name: when the way to it
/// leaves the repository's own folder; when the system will not say what
/// stands on the way, or will not give the file's bytes, in the system's
/// own words; when what it holds is no index; and when the library does
/// not read it, as where its checksum is another, in words of this
/// crate's; and when it names the null id as its shared index and holds
/// an entry with no path, as [`alone`] says. And by its shared index's
/// name, as [`shared`] says.
pub(super) fn judged(repository: &gix::Repository) -> Result<File, TreeError> {
    let (own, hash) = (repository.git_dir(), repository.object_hash());
    let Some(index) = held(own, Path::new(NAME), hash, INDEX)? else {
        return Ok(File::from_state(State::new(hash), own.join(NAME)));
    };
    match index.state.link().map(|link| link.shared_index_checksum) {
        Some(id) if id.is_null() => return alone(index, own, hash),
        Some(id) => shared(own, id, hash)?,
        None => {}
    }
    File::at(own.join(NAME), hash, false, Options::default())
        .map_err(|error| unreadable(INDEX, &in_no_words_of_a_file(&error, UNREAD)))
}

/// Holds an index file as it was read here: where its way ends, its
/// bytes, what they decode to with nothing verified, and the checksum
/// that it states of itself, where that is not the null one.
struct Held {
    /// The place at which the way to the file ends.
    place: PathBuf,
    /// The file's bytes.
    bytes: Vec<u8>,
    /// The index that the bytes hold.
    state: State,
    /// The checksum that the file states, where it states one.
    stated: Option<ObjectId>,
}

/// Returns the index file at which the way `along` ends, from the folder
/// `own`; and nothing where the way ends nowhere.
///
/// # Errors
///
/// [`TreeError::Unreadable`], which opens with `what`: when the way
/// leaves `own`; when the system will not say what stands on the way, or
/// will not give the file's bytes; and when what the file holds is no
/// index.
fn held(own: &Path, along: &Path, hash: Kind, what: &str) -> Result<Option<Held>, TreeError> {
    let refused = |why: &dyn std::fmt::Display| unreadable(what, why);
    let place = match stood(own, along) {
        Ok(Stood::Nowhere) => return Ok(None),
        Ok(Stood::Inside(place)) => place,
        Ok(Stood::Outside) => return Err(refused(&LEAVES)),
        Err(error) => return Err(refused(&error)),
    };
    let bytes = std::fs::read(&place).map_err(|error| refused(&error))?;
    // The decoder wants a time for the state, which is kept only for an
    // index that is read alone, and is asked by nothing here.
    let no_time = State::new(hash).timestamp();
    match State::from_bytes(&bytes, no_time, hash, Options::default()) {
        Ok((state, stated)) => Ok(Some(Held {
            place,
            bytes,
            state,
            stated,
        })),
        Err(_) => Err(refused(&"what it holds is no index in git's form")),
    }
}

/// Returns `index`, the index of the folder `own`, which names the null
/// id as its shared index, read by its own entries alone, as git reads
/// it: its bytes are held to the checksum that it states, where it
/// states one, as the library holds an index that it reads.
///
/// # Errors
///
/// [`TreeError::Unreadable`], by the index's name: when its bytes are
/// not those of its checksum; and when it holds an entry with no path,
/// one part of an entry of a split index, which is not whole without
/// the shared index that this index does not name.
fn alone(index: Held, own: &Path, hash: Kind) -> Result<File, TreeError> {
    let sealed = index.bytes.len().saturating_sub(hash.len_in_bytes());
    let mut hasher = gix::hash::hasher(hash);
    hasher.update(index.bytes.get(..sealed).unwrap_or_default());
    let whole = index
        .stated
        .is_none_or(|stated| hasher.try_finalize().is_ok_and(|made| made == stated));
    if !whole {
        return Err(unreadable(INDEX, &UNREAD));
    }
    let state = &index.state;
    if state
        .entries()
        .iter()
        .any(|entry| entry.path(state).is_empty())
    {
        return Err(unreadable(INDEX, &IN_PARTS));
    }
    Ok(File::from_state(index.state, own.join(NAME)))
}

/// Judges the shared index that a split index names by `id`: the file
/// `sharedindex.` and that id in the folder `own`, the repository's own,
/// where git looks for it and where the library, handed the index by its
/// name there, opens it.
///
/// # Errors
///
/// [`TreeError::Unreadable`], by the shared index's name: as [`held`]
/// says; when it is not there; when it names a shared index itself; when
/// it states no checksum, so that it cannot be held to `id`; and when
/// the library's reader, handed the judged place alone, fails on it, as
/// where its checksum is not `id`.
fn shared(own: &Path, id: ObjectId, hash: Kind) -> Result<(), TreeError> {
    let refused = |why: &dyn std::fmt::Display| unreadable(SHARED, why);
    let name = format!("sharedindex.{id}");
    let Some(shared) = held(own, Path::new(&name), hash, SHARED)? else {
        return Err(refused(
            &"it is not there, and a split index is not read without it",
        ));
    };
    if shared.state.link().is_some() {
        return Err(refused(
            &"it names a shared index itself, and one shared index alone is read",
        ));
    }
    if shared.stated.is_none() {
        return Err(refused(
            &"it states no checksum, and a shared index is held to the id by which the index names it",
        ));
    }
    let named = Options {
        expected_checksum: Some(id),
        ..Options::default()
    };
    File::at(shared.place, hash, false, named)
        .map(|_| ())
        .map_err(|error| refused(&in_no_words_of_a_file(&error, UNREAD)))
}
