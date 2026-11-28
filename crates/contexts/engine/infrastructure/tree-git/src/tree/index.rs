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
//! The index's bytes, and a shared index's, are read here and decoded
//! once each, to learn what they name, before the library is asked. The
//! library is then handed the index by its name in the repository's own
//! folder, beside which it looks for the shared index, as git does,
//! whatever links inside that folder the two ways pass. A checksum that
//! an index states is verified by the library, whatever the configuration
//! states of that: git verifies none when it lists, so an index whose
//! stated checksum is another, one that is cut short, and one with a
//! byte changed are refused here, where git lists by them.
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
/// crate's. And by its shared index's name, as [`shared`] says.
pub(super) fn judged(repository: &gix::Repository) -> Result<File, TreeError> {
    let (own, hash) = (repository.git_dir(), repository.object_hash());
    let Some((_, index)) = held(own, Path::new(NAME), hash, INDEX)? else {
        return Ok(File::from_state(State::new(hash), own.join(NAME)));
    };
    if let Some(link) = index.link() {
        shared(own, link.shared_index_checksum, hash)?;
    }
    File::at(own.join(NAME), hash, false, Options::default())
        .map_err(|error| unreadable(INDEX, &in_no_words_of_a_file(&error, UNREAD)))
}

/// Returns the place at which the way `along` ends, from the folder
/// `own`, and the index that the file there holds, decoded with nothing
/// verified; and nothing where the way ends nowhere.
///
/// # Errors
///
/// [`TreeError::Unreadable`], which opens with `what`: when the way
/// leaves `own`; when the system will not say what stands on the way, or
/// will not give the file's bytes; and when what the file holds is no
/// index.
fn held(
    own: &Path,
    along: &Path,
    hash: Kind,
    what: &str,
) -> Result<Option<(PathBuf, State)>, TreeError> {
    let refused = |why: &dyn std::fmt::Display| unreadable(what, why);
    let place = match stood(own, along) {
        Ok(Stood::Nowhere) => return Ok(None),
        Ok(Stood::Inside(place)) => place,
        Ok(Stood::Outside) => return Err(refused(&LEAVES)),
        Err(error) => return Err(refused(&error)),
    };
    let bytes = std::fs::read(&place).map_err(|error| refused(&error))?;
    // The decoder wants a time for the state, which is not kept: the
    // state is read only for what it names.
    let no_time = State::new(hash).timestamp();
    match State::from_bytes(&bytes, no_time, hash, Options::default()) {
        Ok((state, _)) => Ok(Some((place, state))),
        Err(_) => Err(refused(&"what it holds is no index in git's form")),
    }
}

/// Judges the shared index that a split index names by `id`: the file
/// `sharedindex.` and that id in the folder `own`, the repository's own,
/// where git looks for it and where the library, handed the index by its
/// name there, opens it.
///
/// # Errors
///
/// [`TreeError::Unreadable`], by the shared index's name: as [`held`]
/// says; when it is not there; when it names a shared index itself; and
/// when the library's reader, handed the judged place alone, fails on
/// it, as where its checksum is not `id`.
fn shared(own: &Path, id: ObjectId, hash: Kind) -> Result<(), TreeError> {
    let refused = |why: &dyn std::fmt::Display| unreadable(SHARED, why);
    let name = format!("sharedindex.{id}");
    let Some((place, state)) = held(own, Path::new(&name), hash, SHARED)? else {
        return Err(refused(
            &"it is not there, and a split index is not read without it",
        ));
    };
    if state.link().is_some() {
        return Err(refused(
            &"it names a shared index itself, and one shared index alone is read",
        ));
    }
    let named = Options {
        expected_checksum: Some(id),
        ..Options::default()
    };
    File::at(place, hash, false, named)
        .map(|_| ())
        .map_err(|error| refused(&in_no_words_of_a_file(&error, UNREAD)))
}
