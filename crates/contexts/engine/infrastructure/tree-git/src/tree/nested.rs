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
//! the folder that holds them.
//!
//! Where the library cannot be asked so, the folder is taken for a
//! repository of its own, named and not entered, and nothing more is
//! read or asked: where the way to one of these leaves its start; and
//! where a `.git` that is a folder holds a `commondir`, beside which the
//! library reads a `gitdir` that git does not. A path that a file states
//! from the system's root leaves at its first step, wherever it leads:
//! the path that the `.git` file of a linked working tree states is one,
//! though the folder that it names stands in the tree, so that one tree
//! gives one answer however its top is spelled. So a `.git` that leads
//! out of the tree to no repository hides its folder, which git lists.
//! Where the system will not say what stands on a way, or a way ends
//! nowhere, the folder is none, as where the library finds none.

use std::path::Path;

use super::place::{Stood, at_most, stood};

/// How many bytes are read of a `.git` that is a file: as many as the
/// library reads of one.
const NAMING: usize = 64 * 1024;

/// Returns whether the folder at `place`, a folder of the working tree
/// whose top is `top`, reached from it by plain names, holds a `.git`
/// that makes it a repository of its own.
pub(super) fn holds_a_repository(top: &Path, place: &Path) -> bool {
    match from(top, place, Path::new(".git")) {
        Ok(Stood::Inside(stands)) => told(top, &stands),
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
/// which the way to a folder's `.git` ends, makes a repository: as the
/// library tells it, where each file that it reads for it is inside; and
/// as the first paragraphs of this file say, where one is not.
fn told(top: &Path, stands: &Path) -> bool {
    let a_file = stands.is_file();
    let own = if a_file {
        let Some(holder) = stands.parent() else {
            return false;
        };
        let stated = at_most(stands, NAMING).map(|text| gix::discover::parse::gitdir(&text));
        let Ok(Ok(named)) = stated else {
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
    gix::discover::is_git(stands).is_ok()
}
