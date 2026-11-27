// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository's own configuration, judged before the library opens
//! anything: which folders the library will take for a folder that it is
//! asked to open, and whether the configuration that it will read there
//! is the repository's own.
//!
//! The library reads the `config` of the folder that a repository shares
//! and, where that file says that a working tree has a configuration of
//! its own, the `config.worktree` of the repository's own folder. Each
//! is judged as `place.rs` says, and the repository is opened only where
//! each is the repository's own, or is not there: one that is reached
//! from outside, one of which the system will not say where it stands,
//! one that cannot be read, and one that holds no configuration, each
//! refuse the repository, by the file's name and in words that hold
//! nothing of the file, neither where it stands nor a byte of it.
//!
//! The folders are found by the library's own steps, so that what is
//! judged is what the library will open, however the repository is laid
//! out: a `.git` in the folder, a folder or a file that names one, else
//! the folder itself, where it is a repository's own; and from there the
//! folder that a `commondir` names, which git lets name any folder.

use std::path::{Path, PathBuf};

use gix::config::Source;
use gix::config::file::Metadata;
use gix::config::file::init::Options;
use ports::TreeError;

use super::failure::unreadable;
use super::place::{Stood, stood};

/// Holds the folders that the library takes for a folder that it is
/// asked to open.
pub(super) struct Taken {
    /// The working tree's top, where the folder's own layout says one.
    top: Option<PathBuf>,
    /// The repository's own folder, in which a working tree's own
    /// configuration stands.
    own: PathBuf,
    /// The folder that it shares with its repository, in which the
    /// configuration stands: its own folder, unless a `commondir` there
    /// names another.
    pub(super) shared: PathBuf,
}

/// Returns the folders that the library takes as the repository's where
/// it is asked to open `folder`, found as the library finds them: the
/// `.git` of the folder, where that is a repository's, unless the folder
/// is itself named `.git`; else the folder itself, where it is one. No
/// configuration is read for it. Nothing where the library would open
/// neither.
pub(super) fn taken(folder: &Path) -> Option<Taken> {
    let within = (!folder.ends_with(gix::discover::DOT_GIT_DIR))
        .then(|| folder.join(gix::discover::DOT_GIT_DIR));
    let (taken, kind) = within
        .into_iter()
        .chain([folder.to_path_buf()])
        .find_map(|candidate| {
            let kind = gix::discover::is_git(&candidate).ok()?;
            Some((candidate, kind))
        })?;
    let (own, top) = gix::discover::repository::Path::from_dot_git_dir(taken, kind, folder)?
        .into_repository_and_work_tree_directories();
    let shared = match gix::discover::path::from_plain_file(&own.join("commondir")) {
        Some(Ok(stated)) => own.join(stated),
        Some(Err(_)) | None => own.clone(),
    };
    Some(Taken { top, own, shared })
}

/// Refuses the repository that the library would open at `folder` where
/// a file of the configuration that it would read is there and is not
/// the repository's own to read: the `config` of the shared folder; and,
/// where that file says that a working tree has a configuration of its
/// own, the `config.worktree` of the repository's own folder, which the
/// library reads then alone.
///
/// # Errors
///
/// [`TreeError::Unreadable`], which opens with the file's name and says
/// which of these it is: the file is reached from outside the
/// repository; the system will not say where it stands, or will not give
/// its bytes, in the system's own words; or what it holds is no
/// configuration.
pub(super) fn judged(folder: &Path) -> Result<(), TreeError> {
    let Some(taken) = taken(folder) else {
        return Ok(());
    };
    let repository: Vec<&Path> = taken
        .top
        .iter()
        .chain([&taken.shared])
        .map(PathBuf::as_path)
        .collect();
    let of_its_own = read(&taken.shared.join("config"), "config", &repository)?;
    if of_its_own == Some(true) {
        let _ = read(
            &taken.own.join("config.worktree"),
            "config.worktree",
            &repository,
        )?;
    }
    Ok(())
}

/// Returns whether the configuration at `file`, which is named `name` in
/// a refusal, says that a working tree has a configuration of its own;
/// and nothing where no file stands there.
///
/// # Errors
///
/// As [`judged`].
fn read(file: &Path, name: &str, repository: &[&Path]) -> Result<Option<bool>, TreeError> {
    let refused =
        |why: &dyn std::fmt::Display| unreadable(&format!("The repository's own `{name}`"), why);
    match stood(file, repository) {
        Ok(Stood::Nowhere) => return Ok(None),
        Ok(Stood::Inside) => {}
        Ok(Stood::Outside) => {
            return Err(refused(
                &"it is reached from outside the repository, and no file that is, is read",
            ));
        }
        Err(error) => return Err(refused(&error)),
    }
    let bytes = std::fs::read(file).map_err(|error| refused(&error))?;
    let Ok(stated) = gix::config::File::from_bytes_no_includes(
        &bytes,
        Metadata::from(Source::Local),
        Options::default(),
    ) else {
        return Err(refused(&"what it holds is no configuration in git's form"));
    };
    let of_its_own = stated.boolean("extensions.worktreeConfig");
    Ok(Some(matches!(of_its_own, Ok(Some(true)))))
}
