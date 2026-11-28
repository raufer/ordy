// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a folder of a working tree holds a repository of its own, told
//! from what git reads to tell one and from nothing outside the tree.
//!
//! Git tells a repository by a folder's `.git` (`is_git_directory` and
//! `is_nonbare_repository_dir` of its `setup.c`): the entry itself, a
//! folder or a file that names one; the `HEAD` of that folder; the
//! `commondir` there, where one stands, which names the folder that holds
//! the rest; and whether an `objects` and a `refs` stand in that one. It
//! reads no configuration for it. The library tells one from the same
//! files, and is asked only after each of them was judged as `place.rs`
//! says: the `.git`, the folder that a `.git` file names and the folder
//! that a `commondir` names by a way from the working tree's top; and the
//! `HEAD`, the `commondir`, the `objects` and the `refs` by a way from
//! the folder that holds them. A path that a `.git` file states is taken
//! from the folder that holds the `.git`, whatever links lead from that
//! name to the file, as git takes it.
//!
//! A folder whose `.git` ends, by that way, at the repository's own
//! folder is a folder of the tree, as for git, which compares where the
//! two resolve (`treat_directory` of its `dir.c`): the way from the top
//! by its `.git` is compared, and nothing outside the tree is asked, so
//! a top whose own `.git` is a file, or leaves the tree, has no such
//! folder.
//!
//! Where the library cannot be asked so, the folder is taken for a
//! repository of its own, named and not entered, and nothing more is
//! read or asked: where the way to one of these leaves its start; where
//! a `.git` that is a folder holds a `commondir`, beside which the
//! library reads a `gitdir` that git does not; and where a `.git` that is
//! a file cannot be opened or read, as git names a repository there. A
//! path that a file states from the system's root leaves at its first
//! step, wherever it leads: the path that the `.git` file of a linked
//! working tree states is one, though the folder that it names stands in
//! the tree, so that one tree gives one answer however its top is
//! spelled. So a `.git` that leads out of the tree to no repository hides
//! its folder, which git lists. Where the system will not say what stands
//! on a way, or a way ends nowhere, the folder is none, as where the
//! library finds none; so is one whose `.git` file holds more than is
//! read of one, and one whose `commondir` holds no path or cannot be
//! read, at which git stops.

use std::path::{Path, PathBuf};

use gix::discover::DOT_GIT_DIR as DOT_GIT;

use super::place::{Stood, at_most, stood};

/// How many bytes are read of a `.git` that is a file: as many as the
/// library reads of one.
const NAMING: usize = 64 * 1024;

/// Returns the repository's own folder, as the names under `top`, its
/// working tree's top, give it: the folder at which the way from the top
/// by its `.git` ends. None where that way ends at a file, nowhere or
/// outside, or where the top is itself named `.git`, which the library
/// opens as a repository's own folder and looks into for none.
pub(super) fn own(top: &Path) -> Option<PathBuf> {
    match stood(top, Path::new(DOT_GIT)) {
        Ok(Stood::Inside(stands)) if !top.ends_with(DOT_GIT) && stands.is_dir() => Some(stands),
        Ok(_) | Err(_) => None,
    }
}

/// Returns whether the folder at `place`, a folder of the working tree
/// whose top is `top`, reached from it by plain names, holds a `.git`
/// that makes it a repository of its own: one whose way ends at `own`,
/// the folder of the repository that is read, makes none.
pub(super) fn holds_a_repository(top: &Path, own: Option<&Path>, place: &Path) -> bool {
    match from(top, place, Path::new(DOT_GIT)) {
        Ok(Stood::Inside(stands)) => own != Some(stands.as_path()) && told(top, place, &stands),
        Ok(Stood::Outside) => true,
        Ok(Stood::Nowhere) | Err(_) => false,
    }
}

/// Returns where the way `written` ends, a name of the folder `holder` or
/// a path that a file there states, taken from that folder and judged
/// from `top`, under which `holder` stands by plain names. One written
/// from the system's root is outside, with the top's own path before it
/// too: no spelling of the top is compared with what a file states.
fn from(top: &Path, holder: &Path, written: &Path) -> std::io::Result<Stood> {
    match holder.strip_prefix(top) {
        Ok(beneath) => stood(top, &beneath.join(written)),
        Err(_) => Ok(Stood::Outside),
    }
}

/// Returns whether what stands at `stands`, the place under `top` at
/// which the way to the `.git` of the folder `holder` ends, makes a
/// repository: as the library tells it, where each file that it reads
/// for it is inside; and as the first paragraphs of this file say, where
/// one is not.
fn told(top: &Path, holder: &Path, stands: &Path) -> bool {
    let a_file = stands.is_file();
    let own = if a_file {
        let named = match at_most(stands, NAMING) {
            Ok(text) => gix::discover::parse::gitdir(&text),
            // The system refused the file's bytes: git names a
            // repository there, and so does this.
            Err(error) => return error.raw_os_error().is_some(),
        };
        let Ok(named) = named else {
            return false;
        };
        match from(top, holder, &named) {
            Ok(Stood::Inside(own)) => own,
            Ok(Stood::Outside) => return true,
            Ok(Stood::Nowhere) | Err(_) => return false,
        }
    } else {
        stands.to_path_buf()
    };
    match stood(&own, Path::new("HEAD")) {
        Ok(Stood::Inside(_)) => {}
        Ok(Stood::Outside) => return true,
        Ok(Stood::Nowhere) | Err(_) => return false,
    }
    let shared = match stood(&own, Path::new("commondir")) {
        Ok(Stood::Nowhere) => own,
        Ok(Stood::Outside) => return true,
        Ok(Stood::Inside(_)) if !a_file => return true,
        Ok(Stood::Inside(states)) => match gix::discover::path::from_plain_file(&states) {
            Some(Ok(named)) => match from(top, &own, &named) {
                Ok(Stood::Inside(shared)) => shared,
                Ok(Stood::Outside) => return true,
                Ok(Stood::Nowhere) | Err(_) => return false,
            },
            Some(Err(_)) | None => return false,
        },
        Err(_) => return false,
    };
    for held in ["objects", "refs"] {
        match stood(&shared, Path::new(held)) {
            Ok(Stood::Inside(_)) => {}
            Ok(Stood::Outside) => return true,
            Ok(Stood::Nowhere) | Err(_) => return false,
        }
    }
    gix::discover::is_git(&holder.join(DOT_GIT)).is_ok()
}
