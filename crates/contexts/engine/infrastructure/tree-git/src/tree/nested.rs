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
//! that a `commondir` names by a way from the working tree's top, and the
//! `HEAD` and the `commondir` by a way from the folder that holds them.
//!
//! Where the library cannot be asked so, the folder is taken for a
//! repository of its own, named and not entered, and nothing more is
//! read: where the way to one of these leaves its start, as for a
//! working tree whose `.git` file names its folder by a whole path; and
//! where a `.git` that is a folder holds a `commondir`, beside which the
//! library reads a `gitdir` that git does not. So a `.git` that leads out
//! of the tree to no repository hides its folder, which git lists. Where
//! the system will not say what stands on a way, or a way ends nowhere,
//! the folder is none, as where the library finds none.

use std::path::Path;

use super::place::{Stood, stood};

/// Returns whether the folder at `place`, a folder of the working tree
/// whose top is `top`, reached from it by plain names, holds a `.git`
/// that makes it a repository of its own.
pub(super) fn holds_a_repository(top: &Path, place: &Path) -> bool {
    match under(top, &place.join(".git")) {
        Ok(Stood::Inside(stands)) => told(top, &stands),
        Ok(Stood::Outside) => true,
        Ok(Stood::Nowhere) | Err(_) => false,
    }
}

/// Returns where the way to `path` ends, judged from `top`, where it is
/// written with the top's own path before it; and outside, where it is
/// written otherwise.
fn under(top: &Path, path: &Path) -> std::io::Result<Stood> {
    match path.strip_prefix(top) {
        Ok(along) => stood(top, along),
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
        let Ok(named) = gix::discover::path::from_gitdir_file(stands) else {
            return false;
        };
        match under(top, &named) {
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
    match stood(&own, Path::new("commondir")) {
        Ok(Stood::Nowhere) => {}
        Ok(Stood::Outside) => return true,
        Ok(Stood::Inside(_)) if !a_file => return true,
        Ok(Stood::Inside(states)) => match gix::discover::path::from_plain_file(&states) {
            Some(Ok(shared)) => match under(top, &own.join(shared)) {
                Ok(Stood::Inside(_)) => {}
                Ok(Stood::Outside) => return true,
                Ok(Stood::Nowhere) | Err(_) => return false,
            },
            Some(Err(_)) | None => return false,
        },
        Err(_) => return false,
    }
    gix::discover::is_git(stands).is_ok()
}
