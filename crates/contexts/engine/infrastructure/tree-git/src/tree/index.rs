// SPDX-License-Identifier: MIT OR Apache-2.0
//! A working tree's index, judged by place before the library opens it.
//!
//! The index is the file `index` of the repository's own folder, or the
//! file that the repository's own configuration names by the library's
//! key `gitoxide.core.indexFile`, a path from that folder, which git has
//! no key for. It is looked for as `place.rs` says, by a way that starts
//! at the repository's own folder and never leaves it. One that is not
//! there tracks nothing, as for git before anything is added: every file
//! of the working tree is then untracked. One whose way leaves, that the
//! system will not place, that cannot be read or that holds no index
//! refuses the working tree, by the file's name: without the index the
//! tracked files are not known.
//!
//! The library opens the plain path that was judged, and the file beside
//! it that a split index names as its shared index, which is judged by
//! the same way first: the index's bytes are read here and decoded once
//! to learn that name, before the library is asked. A checksum that the
//! index states is verified by the library, whatever the configuration
//! states of that.
//!
//! No refusal holds a byte of either file, nor the library's words, which
//! may hold one: the reason is the system's own text, or this crate's.

use std::path::{Path, PathBuf};

use gix::index::decode::Options;
use gix::index::{File, State};
use ports::TreeError;

use super::failure::{in_no_words_of_a_file, unreadable};
use super::place::{Stood, stood};

/// The library's key by which a repository's own configuration names its
/// index, by a path from the repository's own folder.
const STATED: &str = "gitoxide.core.indexFile";

/// What opens the refusal of an index.
const INDEX: &str = "The repository's index";

/// What opens the refusal of the shared index of a split index.
const SHARED: &str = "The shared index that the repository's index names";

/// Why a file whose way leaves the repository's own folder refuses.
const LEAVES: &str =
    "the way to it leaves the repository's own folder, and no file reached so is read";

/// Returns the index of `repository`, read from the place at which the
/// way to it ends, under the repository's own folder; and an index that
/// tracks nothing, where the way ends nowhere.
///
/// # Errors
///
/// [`TreeError::Unreadable`], by the index's name, or by its shared
/// index's: when the way to it leaves the repository's own folder; when
/// the system will not say what stands on the way, or will not give the
/// file's bytes, in the system's own words; when what it holds is no
/// index; and when the library does not read it, as where its checksum
/// is another, in words of this crate's.
pub(super) fn judged(repository: &gix::Repository) -> Result<File, TreeError> {
    let (own, hash) = (repository.git_dir(), repository.object_hash());
    let refused = |why: &dyn std::fmt::Display| unreadable(INDEX, why);
    let along = match repository.config_snapshot().string(STATED) {
        Some(stated) => gix::path::from_bstring(stated)
            .map_err(|_| refused(&"the path that the configuration states for it is no path"))?,
        None => PathBuf::from("index"),
    };
    let place = match stood(own, &along) {
        Ok(Stood::Nowhere) => return Ok(File::from_state(State::new(hash), own.join(along))),
        Ok(Stood::Inside(place)) => place,
        Ok(Stood::Outside) => return Err(refused(&LEAVES)),
        Err(error) => return Err(refused(&error)),
    };
    let bytes = std::fs::read(&place).map_err(|error| refused(&error))?;
    // The decoder wants a time for the state, which is not kept: the
    // state is read only for the shared index that it names.
    let no_time = State::new(hash).timestamp();
    let Ok((first, _)) = State::from_bytes(&bytes, no_time, hash, Options::default()) else {
        return Err(refused(&"what it holds is no index in git's form"));
    };
    if let Some(link) = first.link() {
        let name = format!("sharedindex.{}", link.shared_index_checksum);
        shared(own, &place, &name)?;
    }
    File::at(&place, hash, false, Options::default()).map_err(|error| {
        refused(&in_no_words_of_a_file(
            &error,
            "the git library does not read it",
        ))
    })
}

/// Judges the shared index named `name`, which the library opens beside
/// the split index at `index`, a place under the folder `own`: the way to
/// it starts at that folder, as the index's own does. One that is not
/// there is the library's to miss.
fn shared(own: &Path, index: &Path, name: &str) -> Result<(), TreeError> {
    let beside = index.strip_prefix(own).ok().and_then(Path::parent);
    let along = beside.unwrap_or(Path::new("")).join(name);
    match stood(own, &along) {
        Ok(Stood::Inside(_) | Stood::Nowhere) => Ok(()),
        Ok(Stood::Outside) => Err(unreadable(SHARED, &LEAVES)),
        Err(error) => Err(unreadable(SHARED, &error)),
    }
}
