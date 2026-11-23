// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository, opened by its top folder, and the working tree that it
//! gives.

use std::path::{Path, PathBuf};

use gix::bstr::BString;
use gix::config::path::interpolate::Context;
use ports::{TreeError, WorkingTrees};

use super::disk::Fold;
use super::failure::{said, unreadable};
use super::handle::GitTree;
use super::refused::refused;
use super::user::User;

/// The setting of git's that names an exclude file.
pub(super) const EXCLUDES: &str = "core.excludesFile";

/// What the library is told in place of the repository's own word on the
/// names that it reads from a folder: to hand them over as the disk holds
/// them, and never in their precomposed form, since a path of a tree is
/// the disk's own bytes.
const AS_ON_DISK: &str = "core.precomposeUnicode=false";

/// Returns how every repository is opened: with its own configuration
/// alone, and no variable of the process.
fn alone() -> gix::open::Options {
    gix::open::Options::isolated()
}

/// Returns whether the two places are one, whatever link or spelling
/// leads to each.
fn same(one: &Path, other: &Path) -> bool {
    std::fs::canonicalize(one)
        .is_ok_and(|one| std::fs::canonicalize(other).is_ok_and(|other| one == other))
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
    /// The folder as it was given, which a refusal names.
    named: String,
    /// The top of the working tree, as an absolute path, or nothing where
    /// the repository has no working tree.
    top: Option<PathBuf>,
    /// Which spellings of a name the repository holds to be one.
    fold: Fold,
}

impl Repository {
    /// Returns the repository whose top `folder` is, whose working tree
    /// ignores what the exclude file of `user` names beside what the
    /// repository's own files name. A folder that is not absolute is read
    /// from where the process stands now, and from there ever after. A
    /// repository with no working tree, as a bare one, is opened by its
    /// own folder, and gives none.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchFolder`], when nothing stands at `folder`;
    /// [`TreeError::NotAFolder`], when what stands there is no folder;
    /// [`TreeError::InsideRepository`], with the top, when it is a folder
    /// inside a repository and not its top: a folder beneath the top, or
    /// the repository's own folder; [`TreeError::NoWorkingTree`], when it
    /// lies inside a repository that has no working tree;
    /// [`TreeError::NoRepository`], when it can be read and neither it nor
    /// a folder above it is a repository; [`TreeError::Unreadable`], when
    /// the folder or the repository in it cannot be read, with the
    /// system's or the library's own text, and when the repository names
    /// its objects otherwise than by SHA-1, which alone is read: such a
    /// repository is refused by the name of its format, and never read
    /// wrongly.
    pub fn open(folder: impl AsRef<Path>, user: &User) -> Result<Self, TreeError> {
        let named = folder.as_ref().display().to_string();
        let Ok(folder) = std::path::absolute(folder.as_ref()) else {
            return Err(TreeError::NoSuchFolder { folder: named });
        };
        let first = gix::open_opts(folder.clone(), alone())
            .map_err(|error| refused(&folder, &named, &error))?;
        let top = match first.workdir() {
            Some(stands) if same(stands, &folder) => Some(folder.clone()),
            Some(stands) => {
                let top = stands.display().to_string();
                return Err(TreeError::InsideRepository { folder: named, top });
            }
            None => None,
        };
        let stated = first.config_snapshot();
        let fold = Fold {
            case: stated.boolean("core.ignoreCase").unwrap_or(false),
            composed: stated.boolean("core.precomposeUnicode").unwrap_or(false),
        };
        let mut settings = vec![BString::from(AS_ON_DISK)];
        let excludes = exclude_file(stated.string(EXCLUDES), user, top.as_deref(), &named)?;
        if let Some(file) = excludes.and_then(|file| gix::path::into_bstr(file).ok()) {
            let mut setting = BString::from(format!("{EXCLUDES}="));
            setting.extend_from_slice(&file);
            settings.push(setting);
        }
        let inner = gix::open_opts(folder, alone().config_overrides(settings))
            .map_err(|error| unreadable(&format!("The repository `{named}`"), &said(&error)))?;
        Ok(Self {
            inner,
            named,
            top,
            fold,
        })
    }

    /// Returns the repository's working tree: the files as they stand on
    /// disk. Each call gives a tree that looks at the disk afresh.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoWorkingTree`], when the repository has none, as a
    /// bare one; [`TreeError::Unreadable`], when its index cannot be read.
    pub fn working_tree(&self) -> Result<GitTree, TreeError> {
        match &self.top {
            Some(top) => GitTree::working(self.inner.clone(), top.clone(), self.fold),
            None => Err(TreeError::NoWorkingTree {
                folder: self.named.clone(),
            }),
        }
    }
}

/// Returns the exclude file that a working tree honours beside the
/// repository's own files: the one that the repository's own configuration
/// states as `stated`, a `~` at its start standing for the home of `user`;
/// or, where it states none, the user's own. A file that is not absolute
/// is read from `top`, where git, which runs at the top, reads it.
fn exclude_file(
    stated: Option<BString>,
    user: &User,
    top: Option<&Path>,
    named: &str,
) -> Result<Option<PathBuf>, TreeError> {
    let file = match stated {
        Some(stated) => {
            let context = Context {
                home_dir: user.home(),
                ..Context::default()
            };
            let expanded = gix::config::Path::from(stated).interpolate(context);
            let what = format!("The exclude file that the repository `{named}` states");
            Some(expanded.map_err(|error| unreadable(&what, &said(&error)))?)
        }
        None => user.exclude_file(),
    };
    Ok(file.map(|file| top.map_or_else(|| file.clone(), |top| top.join(&file))))
}

/// Gives the working tree of the repository whose top a folder is, as one
/// user sees it: the folder that a command names is asked here.
///
/// A folder that is no repository's top is refused in the way that says
/// what to give: a folder inside a repository with its top, a repository
/// that has no working tree as such, and a folder inside no repository as
/// that.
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
