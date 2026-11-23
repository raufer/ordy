// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository, opened by its folder, and the working tree that it gives.

use std::borrow::Cow;
use std::path::Path;

use gix::bstr::BString;
use ports::TreeError;

use super::failure::unreadable;
use super::handle::GitTree;
use super::user::User;

/// The setting of git's that names an exclude file.
pub(super) const EXCLUDES: &str = "core.excludesFile";

/// Returns why `folder` was not opened: its repository names its objects
/// by a format that is not read, or it is no repository.
fn refused(folder: &Path) -> TreeError {
    match other_format(folder) {
        Some(format) => unreadable(
            &format!("The repository `{}`", folder.display()),
            &format!(
                "its objects are named by `{format}`, and a repository of `sha1` alone is read"
            ),
        ),
        None => TreeError::NoRepository {
            folder: folder.display().to_string(),
        },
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
    /// [`TreeError::NoRepository`], when the folder is neither, or is not
    /// there; [`TreeError::Unreadable`], when the repository names its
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
