// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a folder was not opened as a repository's top, said in the way
//! that tells a caller what to give.

use std::path::{Path, PathBuf};

use gix::discover::upwards::{Options, TrustPolicy};
use ports::TreeError;

use super::failure::{absent, said, unreadable, written};
use super::place::{Stood, stood};

/// Returns why `folder`, which was given as `named`, was not opened, where
/// the library failed with `error`: nothing stands there; what stands
/// there is no folder; the folder cannot be read; it is the top of a
/// repository that cannot be read, or of one whose objects are named by a
/// format that is not read; or it is the top of none, and is refused by
/// what stands above it.
pub(super) fn refused(folder: &Path, named: &str, error: &gix::Error) -> TreeError {
    let named = named.to_owned();
    let metadata = match std::fs::metadata(folder) {
        Ok(metadata) => metadata,
        Err(error) if absent(&error) => return TreeError::NoSuchFolder { folder: named },
        Err(error) => return unreadable(&format!("The folder `{named}`"), &error),
    };
    if !metadata.is_dir() {
        return TreeError::NotAFolder { folder: named };
    }
    match dot_git(folder, &named) {
        DotGit::Closed(refusal) => refusal,
        DotGit::NoRepository => above(folder, named),
        DotGit::Repository => {
            let why = other_format(folder).map_or_else(
                || said(error),
                |format| {
                    format!(
                        "its objects are named by `{format}`, and a repository of `sha1` alone is read"
                    )
                },
            );
            unreadable(&format!("The repository `{named}`"), &why)
        }
    }
}

/// Says what stands as the `.git` of a folder, as git reads it.
enum DotGit {
    /// What git takes for a repository: its own folder, or a file that
    /// names it, with a `HEAD` in it that can be read.
    Repository,
    /// What git would read there could not be read, for the system's
    /// reason: whether a repository stands there is not known, and this is
    /// the refusal.
    Closed(TreeError),
    /// Nothing that git takes for a repository: no entry of that name, a
    /// link that leads nowhere, a folder that holds no repository, or a
    /// file that names none. Also, where git refuses it, a file that names
    /// a linked working tree's own folder whose `commondir` cannot be
    /// read, which the library takes for no repository.
    NoRepository,
}

/// Returns what stands as the `.git` of `place`, which a refusal says as
/// `said_as`, by what git reads of it: the entry itself, through a link;
/// the folder that it names, where it is a file; and the `HEAD` in that
/// folder. Whether its names can be listed is not asked, since git lists
/// none.
fn dot_git(place: &Path, said_as: &str) -> DotGit {
    let dot_git = place.join(".git");
    let closed = |what: &str, error: &std::io::Error| {
        DotGit::Closed(unreadable(&format!("The {what} `{said_as}`"), error))
    };
    let own = match std::fs::metadata(&dot_git) {
        Ok(metadata) if metadata.is_dir() => dot_git.clone(),
        Ok(_) => match std::fs::read(&dot_git) {
            Ok(_) => match gix::discover::path::from_gitdir_file(&dot_git) {
                Ok(named) => named,
                Err(_) => return DotGit::NoRepository,
            },
            Err(error) if absent(&error) => return DotGit::NoRepository,
            Err(error) => return closed("repository", &error),
        },
        Err(error) if absent(&error) => return DotGit::NoRepository,
        Err(error) => return closed("folder", &error),
    };
    match std::fs::File::open(own.join("HEAD")) {
        Ok(_) if gix::discover::is_git(&dot_git).is_ok() => DotGit::Repository,
        Ok(_) => DotGit::NoRepository,
        Err(error) if absent(&error) => DotGit::NoRepository,
        Err(error) => closed("repository", &error),
    }
}

/// Returns the refusal of `folder`, given as `named`, which is the top of
/// no repository: the nearest folder above it whose `.git` cannot be read
/// is refused as unreadable, by its own name, where no repository stands
/// nearer; else the folder lies inside a repository, whose top is said; or
/// it is, or lies inside, a repository that has no working tree; or
/// neither it nor a folder above it is a repository. The search goes up
/// folder by folder on the folder's own disk, reads no variable of the
/// process, and opens nothing that it finds.
fn above(folder: &Path, named: String) -> TreeError {
    for place in folder.ancestors().skip(1) {
        match dot_git(place, &written(place)) {
            DotGit::Closed(refusal) => return refusal,
            DotGit::Repository => break,
            DotGit::NoRepository => {
                // A repository's own folder, of one with no working tree
                // or of the one that the folder lies in, ends the search
                // as a repository does.
                if gix::discover::is_git(place).is_ok() {
                    break;
                }
            }
        }
    }
    let options = Options {
        trust: TrustPolicy::Assume(gix::sec::Trust::Full),
        ..Options::default()
    };
    match gix::discover::upwards_opts(folder, options) {
        Ok((found, _)) => match found.into_repository_and_work_tree_directories() {
            (_, Some(top)) => inside(named, &top),
            (_, None) => TreeError::NoWorkingTree { folder: named },
        },
        Err(error) if error.is_not_found() => TreeError::NoRepository { folder: named },
        Err(error) => unreadable(&format!("The folders above `{named}`"), &said(&error)),
    }
}

/// Returns the refusal of a folder, given as `named`, that lies inside the
/// repository whose top is `top`, written as the tree writes a path: the
/// top as the system gives it, every link resolved, so that it names the
/// repository and none of the words by which a caller reached it; or,
/// where the system cannot resolve it, as where its resolved path passes
/// the system's limit, the top as it was found, and said to be unresolved.
pub(super) fn inside(named: String, top: &Path) -> TreeError {
    let (top, resolved) = std::fs::canonicalize(top)
        .map_or_else(|_| (top.to_path_buf(), false), |resolved| (resolved, true));
    TreeError::InsideRepository {
        folder: named,
        top: written(&top),
        resolved,
    }
}

/// Returns the format by which the repository at `folder` names its
/// objects, where its configuration states one that is not SHA-1. The
/// configuration is the one of the repository's own folder: where `.git`
/// is a file, the folder that it names, and from there the folder that a
/// `commondir` names, as a linked working tree's does.
fn other_format(folder: &Path) -> Option<String> {
    let (_, shared) = own_folders(folder)?;
    let source = gix::config::Source::Local;
    let read = gix::config::File::from_path_no_includes(shared.join("config"), source).ok()?;
    let format = read.string("extensions.objectFormat")?.to_string();
    (!format.eq_ignore_ascii_case("sha1")).then_some(format)
}

/// Returns the folders of the repository whose top is `folder`, as its
/// `.git` names them: its own folder, which is that `.git` or, where it
/// is a file, the folder that it names; and the folder that it shares
/// with its repository, which a `commondir` there names, as a linked
/// working tree's does, and which is its own folder otherwise.
fn own_folders(folder: &Path) -> Option<(PathBuf, PathBuf)> {
    let dot_git = folder.join(".git");
    let own = if dot_git.is_file() {
        gix::discover::path::from_gitdir_file(&dot_git).ok()?
    } else {
        dot_git
    };
    let shared = match gix::discover::path::from_plain_file(&own.join("commondir")) {
        Some(Ok(stated)) => own.join(stated),
        Some(Err(_)) | None => own.clone(),
    };
    Some((own, shared))
}

/// Refuses the repository whose top is `folder`, given as `named`, where
/// a file of its own configuration stands outside it: its `config`, or
/// the `config.worktree` of its own folder. Such a file is another's,
/// and the library is not let read it; the refusal says which of the two
/// it is, and nothing of where the file stands or of what it holds.
///
/// A file of the two that leads nowhere, or of which the system will not
/// say where it leads, is left to the library, which then says why the
/// repository cannot be read. The configuration of a folder that holds no
/// `.git` is not judged: such a folder gives no working tree.
pub(super) fn outside_configuration(folder: &Path, named: &str) -> Result<(), TreeError> {
    let Some((own, shared)) = own_folders(folder) else {
        return Ok(());
    };
    let repository = [folder, shared.as_path()];
    let files = [
        (shared.join("config"), "config"),
        (own.join("config.worktree"), "config.worktree"),
    ];
    for (file, name) in files {
        if matches!(stood(&file, &repository), Ok(Stood::Outside)) {
            let why = format!(
                "its `{name}` stands outside the repository, and no file outside it is read"
            );
            return Err(unreadable(&format!("The repository `{named}`"), &why));
        }
    }
    Ok(())
}
