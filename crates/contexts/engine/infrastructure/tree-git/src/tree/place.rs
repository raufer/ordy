// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a file that a repository's rules come from stands, inside the
//! repository or outside it, judged by what the folders are.
//!
//! The rules come from three files: the exclude file that the
//! repository's own configuration states, its `info/exclude` and its
//! `config`. Each is the repository's own only where it stands inside the
//! repository, under the working tree's top or under the repository's own
//! folder: a file outside is the machine's or the asker's, and would
//! change the answer with them.
//!
//! The system is asked what stands at a path, a link at its end followed
//! as the system follows it, and then what the folder that holds it is,
//! and each folder above that one, up to the system's root: on Unix, the
//! device that holds a folder and the folder's number on it, which the
//! system tells of any folder that the asker may reach, one that it may
//! not list among them. Each is compared with what each folder of the
//! repository is. No text of a path is compared, and the system is never
//! asked to write a path out whole, so a repository whose own path
//! resolves past the system's limit is judged as any other. So no
//! spelling decides, of the file or of the repository's top: not a link,
//! not a `..`, not another case of letters, and not a second name by
//! which a system gives one folder without a link. On a system that is
//! not Unix, what a folder is, is the text that the system resolves its
//! path to, so that a second name that is no link is there another
//! folder.
//!
//! A path is asked as it is written, as git opens it: one that names
//! nothing for the system, as one written with a `/` after a file's name,
//! states nothing, as for git. What stands outside the repository is
//! asked what it is, and never opened. What stands inside is opened once
//! and read from that opening. The place is asked and the file opened in
//! one step, when a tree is made; a writer that changes the folders
//! between the two is not guarded against, and nothing that a path can
//! be asked would guard against one.
//!
//! A hard link is a file of each folder that names it: one inside the
//! repository to a file that also stands outside is read, as git reads
//! it.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use super::failure::absent;

/// How many links are followed at the end of one path: as many as any
/// system that this crate is built for follows there, and no fewer.
const LINKS: usize = 40;

/// What the system says a folder is, as [`what_is`] gives it.
#[cfg(unix)]
type Is = (u64, u64);

/// What the system says a folder is, as [`what_is`] gives it.
#[cfg(not(unix))]
type Is = PathBuf;

/// Returns what the system says the folder at `folder` is, whatever link
/// or spelling leads to it: the device that holds it and its number
/// there. Nothing is opened: the asker need only reach the folder.
#[cfg(unix)]
fn what_is(folder: &Path) -> std::io::Result<Is> {
    use std::os::unix::fs::MetadataExt as _;

    let told = std::fs::metadata(folder)?;
    Ok((told.dev(), told.ino()))
}

/// Returns what the system says the folder at `folder` is: the text that
/// it resolves the folder's path to, every link resolved.
#[cfg(not(unix))]
fn what_is(folder: &Path) -> std::io::Result<Is> {
    std::fs::canonicalize(folder)
}

/// Returns whether the two places are one folder: spelled alike, or one
/// by what the system says each is. Two places of which the system will
/// not say what they are, are one only where they are spelled alike.
pub(super) fn one_folder(one: &Path, other: &Path) -> bool {
    one == other || what_is(one).is_ok_and(|one| what_is(other).is_ok_and(|other| one == other))
}

/// Says where a path of the repository's own leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stood {
    /// Nowhere: nothing stands there, or a part of the path is no folder.
    Nowhere,
    /// To a place outside the repository: under none of its folders.
    Outside,
    /// To a place inside the repository: one of its folders, or under one.
    Inside,
}

/// Returns where `path` leads: nowhere, or inside or outside the
/// repository whose folders are `repository`, its working tree's top and
/// its own folder, which a linked working tree shares.
///
/// A link at the path's end is followed, from the folder that holds it,
/// as the system follows one; what stands at the end is judged by the
/// folder that holds it, or, where it is a folder, by itself.
///
/// # Errors
///
/// The system's own, where it will not say what stands at the path or
/// what a folder above it is, as where a folder on the way may not be
/// entered, the path is longer than the system reads, or its links lead
/// in a circle; and where it will not say what a folder of `repository`
/// is. Who may enter then decides between an answer and a refusal, and
/// never between two answers.
pub(super) fn stood(path: &Path, repository: &[&Path]) -> std::io::Result<Stood> {
    let own = repository
        .iter()
        .map(|folder| what_is(folder))
        .collect::<std::io::Result<Vec<Is>>>()?;
    let mut at = path.to_path_buf();
    for _ in 0..LINKS {
        let told = match std::fs::symlink_metadata(&at) {
            Ok(told) => told,
            Err(error) if absent(&error) => return Ok(Stood::Nowhere),
            Err(error) => return Err(error),
        };
        if told.is_symlink() {
            at = held_in(&at).join(std::fs::read_link(&at)?);
        } else if told.is_dir() {
            return climbed(at, &own);
        } else {
            return climbed(held_in(&at), &own);
        }
    }
    // Links that lead on without an end: the system's own refusal of them.
    std::fs::metadata(path).map(|_| Stood::Outside)
}

/// Returns the folder that holds what `at` names, by the path as it is
/// written: what stands before its last name.
fn held_in(at: &Path) -> PathBuf {
    at.parent().unwrap_or(at).to_path_buf()
}

/// Returns whether `folder`, or a folder above it, is one of `own`, the
/// folders of a repository: it climbs by `..`, which the system reads as
/// the folder above whatever link led to a folder, until the system's
/// root, which is the folder above itself.
fn climbed(mut folder: PathBuf, own: &[Is]) -> std::io::Result<Stood> {
    let mut is = what_is(&folder)?;
    loop {
        if own.contains(&is) {
            return Ok(Stood::Inside);
        }
        folder.push("..");
        let above = what_is(&folder)?;
        if above == is {
            return Ok(Stood::Outside);
        }
        is = above;
    }
}

/// Returns the bytes of the file at `path`, where it leads inside the
/// repository whose folders are `repository`; and nothing where it leads
/// nowhere, or outside.
///
/// # Errors
///
/// As [`stood`]; and the system's own, where what stands inside the
/// repository cannot be opened or read, a folder among it, which is no
/// file of rules.
pub(super) fn read(path: &Path, repository: &[&Path]) -> std::io::Result<Option<Vec<u8>>> {
    match stood(path, repository)? {
        Stood::Nowhere | Stood::Outside => return Ok(None),
        Stood::Inside => {}
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}
