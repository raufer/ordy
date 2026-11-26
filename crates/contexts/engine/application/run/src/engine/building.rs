// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine that builds the graph asked: from the working tree at a folder, read by a parser, to the profile of its graph.

use std::path::Path;

use graph::Unfound;
use ports::{Parser, Projects, Reading, Revision, Tree, TreeError, WorkingTrees};

use super::asked::{Asked, Unanswered};
use super::port::Engine;
use crate::build::{self, AsRead, Stated};
use crate::profile::Profile;

/// Holds what the engine reads the outside through: `trees`, which give the working tree at a folder, `parser`, which reads a file's bytes into its facts, and `projects`, which reads a project's file into what it states of its roots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outside<W, P, J> {
    /// What gives the working tree at a folder.
    pub trees: W,
    /// What reads a file's bytes into its facts.
    pub parser: P,
    /// What reads a project's file into what it states of its roots.
    pub projects: J,
}

/// Answers each question by building the graph asked from the outside: the working tree at the folder asked of, each file read by the parser, each project's file read for what it states of its roots, the codebase linked under the roots given, or under those that its projects state or that are inferred from them where none is given, and the frozen graph's profile.
///
/// The host composes it from the adapters it chooses; a face holds it as
/// an [`Engine`] and never names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Building<W, P, J> {
    outside: Outside<W, P, J>,
}

impl<W, P, J> Building<W, P, J> {
    /// Returns the engine that reads the outside through `outside`.
    #[must_use]
    pub const fn new(outside: Outside<W, P, J>) -> Self {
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

/// Returns why the question of the graph under `folder` has no answer, when the codebase `read` has no roots for the reason `unfound`.
///
/// A root that a project's file states and that holds no file, and a
/// project's file that cannot be read, are the input's: each names the
/// project's file. A root that was given and holds no file, and a project's
/// folder found twice, are faults of the engine's own and none of the
/// files: no option of a command line gives a root, and a tree lists each
/// project's folder once.
pub(super) fn unrooted(folder: &str, read: &AsRead, unfound: &Unfound) -> Unanswered {
    let file_of = |project: &str| read.projects.iter().find(|stated| stated.folder == project);
    match unfound {
        Unfound::Stated { project, root } => match file_of(project) {
            Some(stated) => Unanswered::UnknownRoot {
                folder: folder.to_owned(),
                root: root.clone(),
                source: stated.file.clone(),
            },
            None => unbuilt(folder, unfound),
        },
        Unfound::Unread { project } => match file_of(project) {
            Some(Stated {
                file,
                reading: Reading::Unread(why),
                ..
            }) => Unanswered::UnreadableProject {
                folder: folder.to_owned(),
                project: file.clone(),
                why: why.clone(),
            },
            Some(_) | None => unbuilt(folder, unfound),
        },
        Unfound::Given { .. } | Unfound::Twice { .. } => unbuilt(folder, unfound),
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
/// [`Unanswered::UnknownRoot`], when a root that a project's file states
/// holds no file of the codebase; [`Unanswered::UnreadableProject`], when a
/// project's file cannot be read; [`Unanswered::Unbuilt`], when the
/// codebase has no roots for a fault of the engine's own, a root given that
/// holds no file or a project's folder found twice, or when what it links
/// makes no graph.
pub(super) fn answered(
    folder: &str,
    read: &AsRead,
    given: &[String],
    revision: Revision,
) -> Result<Profile, Unanswered> {
    let roots = build::rooted(read, given).map_err(|unfound| unrooted(folder, read, &unfound))?;
    let snapshot = build::linked(read, &roots)
        .map_err(|twice| unbuilt(folder, &twice))?
        .freeze()
        .map_err(|refused| unbuilt(folder, &refused))?;
    Ok(build::profiled(&snapshot, read, revision))
}

impl<W, P, J> Engine for Building<W, P, J>
where
    W: WorkingTrees + Send + Sync,
    P: Parser + Send + Sync,
    J: Projects + Send + Sync,
{
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered> {
        let folder = asked.folder();
        let tree = self
            .outside
            .trees
            .working_tree(Path::new(folder))
            .map_err(|refused| unanswered(folder, refused))?;
        let read = build::read(&tree, &self.outside.parser, &self.outside.projects)
            .map_err(|refused| unanswered(folder, refused))?;
        answered(folder, &read, asked.roots(), tree.revision())
    }
}
