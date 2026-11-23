// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository, opened by its folder, and the working tree that it gives.

use std::borrow::Cow;
use std::io::ErrorKind;
use std::path::Path;

use gix::bstr::BString;
use ports::{TreeError, WorkingTrees};

use super::failure::unreadable;
use super::handle::GitTree;
use super::user::User;

/// The setting of git's that names an exclude file.
pub(super) const EXCLUDES: &str = "core.excludesFile";

/// Returns why `folder` was not opened: nothing stands there; what stands
/// there is no folder; it cannot be read; its repository names its objects
/// by a format that is not read; or it is the top of no repository.
fn refused(folder: &Path) -> TreeError {
    let named = folder.display().to_string();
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
    match other_format(folder) {
        Some(format) => unreadable(
            &format!("The repository `{named}`"),
            &format!(
                "its objects are named by `{format}`, and a repository of `sha1` alone is read"
            ),
        ),
        None => TreeError::NoRepository { folder: named },
    }
}

/// Returns the format by which the repository at `folder` names its
/// objects, where its own configuration states one that is not SHA-1.
fn other_format(folder: &Path) -> Option<String> {
    let own = [folder.join(".git").join("config"), folder.join("config")]
        .into_iter()
        .find(|file| file.is_file())?;
    let read = gix::config::File::from_path_no_includes(own, gix::config::Source::Local).ok()?;
    let format = read.string("extensions.objectFormat")?.to_string();
    (!format.eq_ignore_ascii_case("sha1")).then_some(format)
}

/// Holds one repository, which gives its working tree.
///
/// It is opened with the repository's own configuration, and of the
/// user's configuration one setting alone, which file is the user's own
/// exclude file ([`User`]): no variable of the environment and no other
/// configuration of the user or of the machine is read, so that no hook,
/// filter, alias, credential or address of theirs takes part.
pub struct Repository {
    /// The library's handle of the repository.
    inner: gix::Repository,
}

impl Repository {
    /// Returns the repository whose top or whose own folder is `folder`,
    /// whose working tree ignores what the exclude file of `user` names
    /// beside what the repository's own files name.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchFolder`], when nothing stands at `folder`;
    /// [`TreeError::NotAFolder`], when what stands there is no folder;
    /// [`TreeError::NoRepository`], when it is a folder and neither a
    /// repository's top nor its own folder; [`TreeError::Unreadable`],
    /// when the folder cannot be read, and when the repository names its
    /// objects otherwise than by SHA-1, which alone is read: such a
    /// repository is refused by the name of its format, and never read
    /// wrongly.
    pub fn open(folder: impl AsRef<Path>, user: &User) -> Result<Self, TreeError> {
        let folder = folder.as_ref();
        let Ok(inner) = gix::open_opts(folder, gix::open::Options::isolated()) else {
            return Err(refused(folder));
        };
        // The repository's own word on its exclude file comes before the
        // user's, as git reads the two: the user's is handed over only
        // where the repository states none.
        let own = inner.config_snapshot().string(EXCLUDES).is_some();
        let stated = user
            .exclude_file()
            .filter(|_| !own)
            .and_then(|file| gix::path::into_bstr(file).ok().map(Cow::into_owned));
        let Some(file) = stated else {
            return Ok(Self { inner });
        };
        let mut setting = BString::from(format!("{EXCLUDES}="));
        setting.extend_from_slice(&file);
        let options = gix::open::Options::isolated().config_overrides([setting]);
        match gix::open_opts(folder, options) {
            Ok(inner) => Ok(Self { inner }),
            Err(_) => Err(refused(folder)),
        }
    }

    /// Returns the repository's working tree: the files as they stand on
    /// disk. Each call gives a tree that looks at the disk afresh.
    ///
    /// # Errors
    ///
    /// [`TreeError::Unreadable`], when the repository is bare, and so has
    /// no working tree.
    pub fn working_tree(&self) -> Result<GitTree, TreeError> {
        match self.inner.workdir() {
            Some(top) => Ok(GitTree::working(self.inner.clone(), top.to_owned())),
            None => Err(unreadable("The working tree", &"the repository is bare")),
        }
    }
}

/// Gives the working tree of the repository whose top a folder is, as one
/// user sees it: the folder that a command names is asked here.
///
/// A folder inside a repository that is not its top is the top of no
/// repository, and is refused as such.
pub struct Repositories {
    /// The user whose own exclude file each working tree honours.
    user: User,
}

impl Repositories {
    /// Returns the repositories as `user` sees them.
    #[must_use]
    pub const fn of(user: User) -> Self {
        Self { user }
    }
}

impl WorkingTrees for Repositories {
    type Tree = GitTree;

    fn working_tree(&self, folder: &Path) -> Result<GitTree, TreeError> {
        Repository::open(folder, &self.user)?.working_tree()
    }
}
