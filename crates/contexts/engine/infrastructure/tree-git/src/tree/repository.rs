// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository, opened by its top folder, and the working tree that it
//! gives.

use std::path::{Component, Path, PathBuf};

use gix::bstr::BString;
use ports::{TreeError, WorkingTrees};

use super::failure::written;
use super::fold::Fold;
use super::handle::GitTree;
use super::refused::{inside, refused};

/// The setting of git's that names an exclude file.
const EXCLUDES: &str = "core.excludesFile";

/// The openings of a path that a configuration states which stand for a
/// place that git finds by who runs it, and that lies outside every
/// repository: a home, the asker's own or a user's by name, and the
/// folder of a git program.
const BY_WHO_ASKS: [&str; 2] = ["~", "%(prefix)/"];

/// Returns whether the two places are one: spelled alike, or resolved to
/// one by the system, whatever link or spelling leads to each. Two
/// spellings that the system cannot resolve, as where a resolved path
/// passes its limit, are one only where they are alike.
fn same(one: &Path, other: &Path) -> bool {
    one == other
        || std::fs::canonicalize(one)
            .is_ok_and(|one| std::fs::canonicalize(other).is_ok_and(|other| one == other))
}

/// Holds one repository, which gives its working tree.
///
/// It is opened with the repository's own configuration alone, the file
/// `config` of its own folder and nothing that the file includes: no
/// variable of the environment and no configuration of a user or of the
/// machine is read, so that no exclude file, hook, filter, alias,
/// credential or address of theirs takes part, and one repository gives
/// one working tree whoever asks.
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
    /// The exclude file that its working tree honours beside the
    /// repository's own files: the one that its own configuration states,
    /// where that file stands inside the repository.
    excludes: Option<PathBuf>,
}

impl Repository {
    /// Returns the repository whose top `folder` is, whose working tree
    /// ignores what the repository's own files name, and no file of a
    /// user's. A folder that is not absolute is read from where the
    /// process stands now, and from there ever after. A repository with
    /// no working tree, as a bare one, is opened by its own folder, and
    /// gives none.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchFolder`], when nothing stands at `folder`;
    /// [`TreeError::NotAFolder`], when what stands there is no folder;
    /// [`TreeError::InsideRepository`], with the top as the system gives it,
    /// its links resolved, or as it was found where the system cannot
    /// resolve it, when it is a folder inside a repository and not its top:
    /// a folder beneath the top, or the repository's own folder;
    /// [`TreeError::NoWorkingTree`], when it lies inside a repository that
    /// has no working tree;
    /// [`TreeError::NoRepository`], when it can be read and neither it nor
    /// a folder above it is a repository. A `.git` that git takes for no
    /// repository, an empty folder or a file that names none, makes its
    /// folder the top of none, which is refused by what stands above it.
    /// [`TreeError::Unreadable`], when the folder or the repository in it
    /// cannot be read, with the system's or the library's own text; when
    /// a folder above it holds a `.git` that cannot be read, and no
    /// repository stands nearer, by that folder's name; and when the
    /// repository names its objects otherwise than by SHA-1, which alone
    /// is read: such a repository is refused by the name of its format,
    /// and never read wrongly.
    pub fn open(folder: impl AsRef<Path>) -> Result<Self, TreeError> {
        let named = written(folder.as_ref());
        let Ok(folder) = std::path::absolute(folder.as_ref()) else {
            return Err(TreeError::NoSuchFolder { folder: named });
        };
        let inner = gix::open_opts(folder.clone(), gix::open::Options::isolated())
            .map_err(|error| refused(&folder, &named, &error))?;
        let top = match inner.workdir() {
            Some(stands) if same(stands, &folder) => Some(folder.clone()),
            Some(stands) => return Err(inside(named, stands)),
            None => None,
        };
        let (fold, excludes) = {
            let stated = inner.config_snapshot();
            let fold = Fold {
                case: stated.boolean("core.ignoreCase").unwrap_or(false),
                composed: stated.boolean("core.precomposeUnicode").unwrap_or(false),
            };
            let own = stated.string(EXCLUDES);
            (fold, exclude_file(own, top.as_deref(), inner.common_dir()))
        };
        Ok(Self {
            inner,
            named,
            top,
            fold,
            excludes,
        })
    }

    /// Returns the repository's working tree: the files as they stand on
    /// disk. Each call gives a tree that looks at the disk afresh.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoWorkingTree`], when the repository has none, as a
    /// bare one; [`TreeError::Unreadable`], when its index, its own
    /// `info/exclude` or the exclude file that it states cannot be read.
    pub fn working_tree(&self) -> Result<GitTree, TreeError> {
        match &self.top {
            Some(top) => GitTree::working(
                self.inner.clone(),
                top.clone(),
                self.fold,
                self.excludes.clone(),
            ),
            None => Err(TreeError::NoWorkingTree {
                folder: self.named.clone(),
            }),
        }
    }
}

/// Returns `path`, which is absolute, with each `..` taken away together
/// with the part before it, in the text alone: no link is resolved, and
/// the disk is not asked.
fn resolved(path: &Path) -> PathBuf {
    let mut resolved = PathBuf::new();
    for part in path.components() {
        if part == Component::ParentDir {
            resolved.pop();
        } else {
            resolved.push(part);
        }
    }
    resolved
}

/// Returns the exclude file that a working tree honours beside the
/// repository's own files: the one that the repository's own configuration
/// states as `stated`, where it stands inside the repository, under `top`
/// or under `own`, the repository's own folder, which a linked working
/// tree shares; and none otherwise, so that one repository gives one
/// answer whoever asks and on whichever machine.
///
/// The path is taken from `top` where it is not absolute, as git, which
/// runs at the top, takes it, and is judged as it is written, each `.` and
/// `..` resolved in the text. So a file that is stated outside the
/// repository is not read, and refuses nothing: one under a home or under
/// the folder of a git program, by an opening of [`BY_WHO_ASKS`], and one
/// outside by a whole path or by a `..`. The file is then read by the
/// path as it was stated, which the system resolves: no link is looked
/// for, so a path inside the repository that a link leads out of it is
/// read all the same. No answer names a stated file that was not read.
fn exclude_file(stated: Option<BString>, top: Option<&Path>, own: &Path) -> Option<PathBuf> {
    let stated = gix::config::Path::from(stated?).value;
    let by_who_asks = |opening: &&str| stated.starts_with(opening.as_bytes());
    if BY_WHO_ASKS.iter().any(by_who_asks) {
        return None;
    }
    let file = top?.join(gix::path::from_bstring(stated).ok()?);
    let written = resolved(&file);
    let inside = [top?, own]
        .iter()
        .any(|folder| written.starts_with(resolved(folder)));
    inside.then_some(file)
}

/// Gives the working tree of the repository whose top a folder is: the
/// folder that a command names is asked here.
///
/// A folder that is no repository's top is refused in the way that says
/// what to give: a folder inside a repository with its top, a repository
/// that has no working tree as such, and a folder inside no repository as
/// that.
#[derive(Clone, Copy, Debug, Default)]
pub struct Repositories;

impl WorkingTrees for Repositories {
    type Tree = GitTree;

    fn working_tree(&self, folder: &Path) -> Result<GitTree, TreeError> {
        Repository::open(folder)?.working_tree()
    }
}
