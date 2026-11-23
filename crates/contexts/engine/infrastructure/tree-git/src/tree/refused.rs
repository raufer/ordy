// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a folder was not opened as a repository's top, said in the way
//! that tells a caller what to give.

use std::io::ErrorKind;
use std::path::Path;

use gix::discover::upwards::{Options, TrustPolicy};
use ports::TreeError;

use super::failure::{said, unreadable};

/// Returns why `folder`, which was given as `named`, was not opened, where
/// the library failed with `error`: nothing stands there; what stands
/// there is no folder; the folder cannot be read; it holds a repository
/// that cannot be read, or one whose objects are named by a format that
/// is not read; or it holds none, and is refused by what stands above it.
pub(super) fn refused(folder: &Path, named: &str, error: &gix::Error) -> TreeError {
    let named = named.to_owned();
    let metadata = match std::fs::metadata(folder) {
        Ok(metadata) => metadata,
        Err(error) => {
            let absent = matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
            return if absent {
                TreeError::NoSuchFolder { folder: named }
            } else {
                unreadable(&format!("The folder `{named}`"), &error)
            };
        }
    };
    if !metadata.is_dir() {
        return TreeError::NotAFolder { folder: named };
    }
    match std::fs::symlink_metadata(folder.join(".git")) {
        Ok(_) => {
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
        Err(missing) if missing.kind() == ErrorKind::NotFound => above(folder, named),
        Err(other) => unreadable(&format!("The folder `{named}`"), &other),
    }
}

/// Returns the refusal of `folder`, given as `named`, which holds no
/// `.git`: it lies inside a repository, whose top is said; or it is, or
/// lies inside, a repository that has no working tree; or neither it nor
/// a folder above it is a repository. The search goes up folder by folder
/// on the folder's own disk, reads no variable of the process, and opens
/// nothing that it finds.
fn above(folder: &Path, named: String) -> TreeError {
    let options = Options {
        trust: TrustPolicy::Assume(gix::sec::Trust::Full),
        ..Options::default()
    };
    match gix::discover::upwards_opts(folder, options) {
        Ok((found, _)) => match found.into_repository_and_work_tree_directories() {
            (_, Some(top)) => TreeError::InsideRepository {
                folder: named,
                top: top.display().to_string(),
            },
            (_, None) => TreeError::NoWorkingTree { folder: named },
        },
        Err(error) if error.is_not_found() => TreeError::NoRepository { folder: named },
        Err(error) => unreadable(&format!("The folders above `{named}`"), &said(&error)),
    }
}

/// Returns the format by which the repository at `folder` names its
/// objects, where its configuration states one that is not SHA-1. The
/// configuration is the one of the repository's own folder: where `.git`
/// is a file, the folder that it names, and from there the folder that a
/// `commondir` names, as a linked working tree's does.
fn other_format(folder: &Path) -> Option<String> {
    let dot_git = folder.join(".git");
    let own = if dot_git.is_file() {
        gix::discover::path::from_gitdir_file(&dot_git).ok()?
    } else {
        dot_git
    };
    let shared = match gix::discover::path::from_plain_file(&own.join("commondir")) {
        Some(Ok(stated)) => own.join(stated),
        Some(Err(_)) | None => own,
    };
    let source = gix::config::Source::Local;
    let read = gix::config::File::from_path_no_includes(shared.join("config"), source).ok()?;
    let format = read.string("extensions.objectFormat")?.to_string();
    (!format.eq_ignore_ascii_case("sha1")).then_some(format)
}
