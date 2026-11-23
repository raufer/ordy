// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine that builds the graph asked: from the working tree at a folder, read by a parser, to the profile of its graph.

use std::path::Path;

use graph::Unfound;
use ports::{Parser, Tree, TreeError, WorkingTrees};

use super::asked::{Asked, Unanswered};
use super::port::Engine;
use crate::build;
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
        TreeError::InsideRepository { top, .. } => Unanswered::InsideRepository { folder, top },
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
        let unbuilt = |why: String| Unanswered::Unbuilt {
            folder: folder.to_owned(),
            why,
        };
        let roots = build::rooted(&read, asked.roots()).map_err(|unfound| match unfound {
            Unfound::Given { root } => Unanswered::UnknownRoot {
                root,
                source: "given".to_owned(),
            },
            Unfound::Stated { project, root } => Unanswered::UnknownRoot {
                root,
                source: if project == "." {
                    "pyproject.toml".to_owned()
                } else {
                    format!("{project}/pyproject.toml")
                },
            },
            unread @ Unfound::Unread { .. } => unbuilt(unread.to_string()),
        })?;
        let snapshot =
            build::linked(&read, &roots).map_err(|refused| unbuilt(refused.to_string()))?;
        Ok(build::profiled(&snapshot, &read, tree.revision()))
    }
}
