// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each request of a tree that cannot be answered, named for its condition.

use std::fmt;

use written::Written;

use super::path::TreePath;

/// Names why a request of a tree, or for a tree, was not answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeError {
    /// No revision of this name is there, in a history that is whole.
    NoSuchRevision {
        /// The name that was asked for.
        revision: String,
    },
    /// The history is cut, as a shallow clone's is, and holds no revision
    /// of this name: the revision may stand before the cut, or the name
    /// may be wrong, and the two cannot be told apart.
    Shallow {
        /// The name that was asked for.
        revision: String,
    },
    /// The history holds the revision, and not every object beneath it:
    /// a tree or a file's bytes that it names are absent, as from a clone
    /// made with a filter, or from a damaged repository.
    MissingObjects {
        /// The history's own id of the revision.
        revision: String,
        /// The path whose tree or bytes are absent, from the revision's
        /// top: none for the top's own tree.
        path: Option<TreePath>,
    },
    /// The history holds the revision, and it records a path that no
    /// checkout can hold, as git refuses to check one out: a name that
    /// holds `/` or is empty, `.` or `..`, a part named `.git` in any case,
    /// or a link whose target is longer than a target may be.
    InvalidPath {
        /// The history's own id of the revision.
        revision: String,
        /// The path, from the revision's top, as the tree writes a path:
        /// each byte that is no UTF-8 written as `\x` and its two
        /// hexadecimal digits, and a backslash as two.
        path: String,
        /// Why no checkout can hold it, with no full stop.
        why: String,
    },
    /// The bytes name no place inside a tree: they are empty, hold a NUL
    /// byte, or hold a part that is empty, `.` or `..`.
    Outside {
        /// The bytes that were given as a path.
        path: Vec<u8>,
    },
    /// The tree holds no file at the path: nothing stands there, or a
    /// folder does, or a part above the path's last is a file, a link or a
    /// nested tree, beneath which a tree holds nothing. A path names an
    /// entry by its exact bytes, so another spelling of an entry's name,
    /// by case or by Unicode normalisation, is no such file.
    NoSuchFile {
        /// The path that was asked for.
        path: TreePath,
    },
    /// The path names a link or a nested tree, which have no bytes to give:
    /// neither is followed.
    NotAFile {
        /// The path that was asked for.
        path: TreePath,
    },
    /// Two paths cannot both stand in one tree: the second is a file, a
    /// link or a nested tree, and the first lies beneath it.
    Beneath {
        /// The path that lies beneath the other.
        path: TreePath,
        /// The path that is no folder.
        above: TreePath,
    },
    /// Nothing stands where a folder was named.
    NoSuchFolder {
        /// The folder that was given.
        folder: String,
    },
    /// What stands where a folder was named is no folder.
    NotAFolder {
        /// The folder that was given.
        folder: String,
    },
    /// The folder is there and can be read, and neither it nor a folder
    /// above it is a repository, where a repository's tree was asked for.
    NoRepository {
        /// The folder that was given.
        folder: String,
    },
    /// The folder is there, inside a repository, and is not its top, where
    /// a repository's tree was asked for: a folder beneath the top, or the
    /// repository's own folder.
    InsideRepository {
        /// The folder that was given.
        folder: String,
        /// The top folder of the repository that the folder is inside.
        top: String,
        /// Whether `top` is the folder as the system gives it, every link
        /// resolved, which names the repository and none of the words by
        /// which a caller reached it. Where the system could not resolve
        /// it, as where its resolved path passes the system's limit, `top`
        /// is the folder as it was found, which may hold those words.
        resolved: bool,
    },
    /// The folder is a repository that has no working tree, or lies inside
    /// one, where a working tree was asked for.
    NoWorkingTree {
        /// The folder that was given.
        folder: String,
    },
    /// The store or the folder behind the tree could not be read.
    Unreadable {
        /// What was being read, as the words that open the refusal's
        /// sentence: a noun phrase with its capital and no full stop, such
        /// as ``The folder `/srv/code` ``.
        what: String,
        /// Why it was not read, in the words of whatever refused, with no
        /// full stop.
        why: String,
    },
}

impl fmt::Display for TreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchRevision { revision } => write!(
                formatter,
                "No revision `{revision}` is there. Name a revision that the repository holds."
            ),
            Self::Shallow { revision } => write!(
                formatter,
                "The history is cut and holds no revision `{revision}`: the revision may stand before the cut, or the name may be wrong. Fetch the history back to it, the whole of it with `git fetch --unshallow` or as far as it with `git fetch --deepen=<n>`, or check the name."
            ),
            Self::MissingObjects {
                revision,
                path: None,
            } => write!(
                formatter,
                "The history holds revision `{revision}` and not its top's tree. Fetch every object, as with `git fetch --refetch --no-filter` in a clone made with a filter."
            ),
            Self::MissingObjects {
                revision,
                path: Some(path),
            } => write!(
                formatter,
                "The history holds revision `{revision}` and not the object at `{path}`. Fetch every object, as with `git fetch --refetch --no-filter` in a clone made with a filter."
            ),
            Self::InvalidPath {
                revision,
                path,
                why,
            } => write!(
                formatter,
                "Revision `{revision}` records `{path}`, which no checkout can hold: {why}. Name another revision."
            ),
            Self::Outside { path } => write!(
                formatter,
                "`{}` names no place inside a tree: it is empty, holds a NUL byte, or holds a part that is empty, `.` or `..`. Give a path from the tree's top, with `/` between its parts.",
                Written(path)
            ),
            Self::NoSuchFile { path } => write!(
                formatter,
                "The tree holds no file at `{path}`. Ask for a path that the tree lists as a file, spelled as the tree spells it."
            ),
            Self::NotAFile { path } => write!(
                formatter,
                "`{path}` is a link or a nested tree, and neither is followed. Ask for a path that the tree lists as a file."
            ),
            Self::Beneath { path, above } => write!(
                formatter,
                "`{path}` cannot stand beneath `{above}`, which is a file, a link or a nested tree, and no folder. Put one of the two at another path."
            ),
            Self::NoSuchFolder { folder } => write!(
                formatter,
                "No folder `{folder}` is there. Give a folder that is there."
            ),
            Self::NotAFolder { folder } => write!(
                formatter,
                "`{folder}` is there, and is no folder. Give a folder."
            ),
            Self::NoRepository { folder } => write!(
                formatter,
                "`{folder}` is a folder, and inside no repository. Give the top folder of a repository."
            ),
            Self::InsideRepository { folder, top, .. } => write!(
                formatter,
                "`{folder}` is inside a repository, and is not its top. Give the repository's top folder, `{top}`."
            ),
            Self::NoWorkingTree { folder } => write!(
                formatter,
                "`{folder}` is a repository with no working tree, or lies inside one. Give the top folder of a repository that has a working tree."
            ),
            Self::Unreadable { what, why } => write!(
                formatter,
                "{what} could not be read: {why}. Mend what refused, and ask again."
            ),
        }
    }
}

impl std::error::Error for TreeError {}
