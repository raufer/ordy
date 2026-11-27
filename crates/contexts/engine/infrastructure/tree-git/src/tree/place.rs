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
//! The system is asked where a path leads, every link on it resolved, and
//! then what each folder from there up is: on Unix, the device that holds
//! the folder and the folder's number on it, which the system tells of
//! any folder that the asker may reach, one that it may not list among
//! them. Each is compared with what each folder of the repository is, and
//! no text of a path is compared. So no spelling decides, of the file or
//! of the repository's top: not a link, not a `..`, not another case of
//! letters, and not a second name by which a system gives one folder
//! without a link. On a system that is not Unix, what a folder is, is the
//! text that the system resolves its path to, so that a second name that
//! is no link is there another folder.
//!
//! What stands outside the repository is asked what it is, and never
//! opened. What stands
//! inside is opened by the path as it is written, as git opens it, and
//! read from that one opening: a path that the system resolves and does
//! not open as a file, as one written with a `/` after a file's name,
//! states nothing, as for git. The place is asked and the file opened in
//! one step, when a tree is made; a writer that changes the folders
//! between the two is not guarded against, and nothing that a path can
//! be asked would guard against one.
//!
//! A hard link is a file of each folder that names it: one inside the
//! repository to a file that also stands outside is read, as git reads
//! it.

use std::io::Read as _;
use std::path::Path;

use super::failure::absent;

/// Returns what the system says the folder at `folder` is, whatever link
/// or spelling leads to it: the device that holds it and its number
/// there. Nothing is opened: the asker need only reach the folder.
#[cfg(unix)]
fn what_is(folder: &Path) -> std::io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt as _;

    let told = std::fs::metadata(folder)?;
    Ok((told.dev(), told.ino()))
}

/// Returns what the system says the folder at `folder` is: the text that
/// it resolves the folder's path to, every link resolved.
#[cfg(not(unix))]
fn what_is(folder: &Path) -> std::io::Result<std::path::PathBuf> {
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
/// # Errors
///
/// The system's own, where it will not say where the path leads, as
/// where a folder on the way may not be entered, the path is longer than
/// the system reads, or its links lead in a circle; and where it will
/// not say what a folder of `repository` is. Who may enter then decides
/// between an answer and a refusal, and never between two answers.
pub(super) fn stood(path: &Path, repository: &[&Path]) -> std::io::Result<Stood> {
    let place = match std::fs::canonicalize(path) {
        Ok(place) => place,
        Err(error) if absent(&error) => return Ok(Stood::Nowhere),
        Err(error) => return Err(error),
    };
    let own = repository
        .iter()
        .map(|folder| what_is(folder))
        .collect::<std::io::Result<Vec<_>>>()?;
    // The place itself is asked too: a folder may be one of the
    // repository's own, and a file is never what a folder is.
    let inside = place
        .ancestors()
        .filter_map(|above| what_is(above).ok())
        .any(|above| own.contains(&above));
    Ok(if inside {
        Stood::Inside
    } else {
        Stood::Outside
    })
}

/// Returns the bytes of the file at `path`, where it leads inside the
/// repository whose folders are `repository` and opens as a file; and
/// nothing where it leads nowhere or outside, or does not open, as
/// written, because nothing stands there or a part of it is no folder.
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
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if absent(&error) => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}
