// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine that builds the graph asked: from the working tree at a folder, read by a parser, to the profile of its graph.

use std::path::Path;

use graph::Unfound;
use ports::{Parser, Revision, Tree, TreeError, WorkingTrees};

use super::asked::{Asked, Unanswered};
use super::port::Engine;
use crate::build::{self, AsRead};
use crate::profile::Profile;

/// Holds what the engine reads the outside through: `trees`, which give the working tree at a folder, and `parser`, which reads a file's bytes into its facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outside<W, P> {
    /// What gives the working tree at a folder.
    pub trees: W,
    /// What reads a file's bytes into its facts.
    pub parser: P,
}

/// Answers each question by building the graph asked from the outside: the working tree at the folder asked of, each file read by the parser, the codebase linked under the roots given, or under those inferred from its projects where none is given, and the frozen graph's profile.
///
/// The host composes it from the adapters it chooses; a face holds it as
/// an [`Engine`] and never names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Building<W, P> {
    outside: Outside<W, P>,
}

impl<W, P> Building<W, P> {
    /// Returns the engine that reads the outside through `outside`.
    #[must_use]
    pub const fn new(outside: Outside<W, P>) -> Self {
        Self { outside }
    }
}

/// Returns why the question of the graph under `folder` has no answer, when its tree refused as `refused` says.
fn unanswered(folder: &str, refused: TreeError) -> Unanswered {
    let folder = folder.to_owned();
    match refused {
        TreeError::NoSuchFolder { .. } | TreeError::NotAFolder { .. } => {
            Unanswered::NoSuchFolder { folder }
        }
        TreeError::NoRepository { .. } => Unanswered::NoRepository { folder },
        TreeError::InsideRepository { top, resolved, .. } => Unanswered::InsideRepository {
            folder,
            top,
            resolved,
        },
        TreeError::NoWorkingTree { .. } => Unanswered::BareRepository { folder },
        TreeError::Unreadable { what, why } => Unanswered::Unreadable {
            folder,
            why: format!("{what}: {why}"),
        },
        refused @ (TreeError::NoSuchRevision { .. }
        | TreeError::Shallow { .. }
        | TreeError::Outside { .. }
        | TreeError::NoSuchFile { .. }
        | TreeError::NotAFile { .. }
        | TreeError::Beneath { .. }) => Unanswered::Unreadable {
            folder,
            why: refused.to_string(),
        },
    }
}

/// Returns why the question of the graph under `folder` has no answer, when the codebase as read has no roots for the reason `unfound`.
///
/// Each is a fault of the engine's own, and none of the files: this
/// version reads no project's statement of its roots, so none is stated or
/// unread; a tree lists each project's folder once; and no option of a
/// command line gives a root.
pub(super) fn unrooted(folder: &str, unfound: &Unfound) -> Unanswered {
    match unfound {
        Unfound::Given { .. }
        | Unfound::Stated { .. }
        | Unfound::Unread { .. }
        | Unfound::Twice { .. } => unbuilt(folder, unfound),
    }
}

/// Returns why the question of the graph under `folder` has no answer, when what was read makes no graph for the reason `why`.
fn unbuilt(folder: &str, why: &impl ToString) -> Unanswered {
    Unanswered::Unbuilt {
        folder: folder.to_owned(),
        why: why.to_string(),
    }
}

/// Returns the profile of the codebase `read` from the files at `revision` under `folder`, linked under the roots `given`, or under those inferred from its projects where none is given.
///
/// # Errors
///
/// [`Unanswered::Unbuilt`], when the codebase has no roots, or when what it
/// links makes no graph.
pub(super) fn answered(
    folder: &str,
    read: &AsRead,
    given: &[String],
    revision: Revision,
) -> Result<Profile, Unanswered> {
    let roots = build::rooted(read, given).map_err(|unfound| unrooted(folder, &unfound))?;
    let snapshot = build::linked(read, &roots)
        .map_err(|twice| unbuilt(folder, &twice))?
        .freeze()
        .map_err(|refused| unbuilt(folder, &refused))?;
    Ok(build::profiled(&snapshot, read, revision))
}

impl<W, P> Engine for Building<W, P>
where
    W: WorkingTrees + Send + Sync,
    P: Parser + Send + Sync,
{
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered> {
        let folder = asked.folder();
        let tree = self
            .outside
            .trees
            .working_tree(Path::new(folder))
            .map_err(|refused| unanswered(folder, refused))?;
        let read = build::read(&tree, &self.outside.parser)
            .map_err(|refused| unanswered(folder, refused))?;
        answered(folder, &read, asked.roots(), tree.revision())
    }
}
