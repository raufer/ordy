// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of the codebase as read, given or found in its projects, and the codebase linked under them into the content of a graph.

use graph::{
    Builder, Codebase, Empty, Found, Project, Root, Statements, States, Twice, Unfound, Written,
    kind, link, roots,
};

use ports::Reading;

use super::read::AsRead;

/// Holds what linking found beyond the graph's content: the roots, with the stated roots dropped and the projects passed over, and what the statements name outside the codebase, counted by statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Linked {
    /// The roots, with the stated roots dropped and the projects passed over.
    pub(crate) found: Found,
    /// What the statements name outside the codebase.
    pub(crate) statements: Statements,
}

/// Returns the roots of `read`, in their order, with the stated roots dropped and the projects passed over: `given`, each the path of a folder from the top, where any is given; else each project's own, stated by its file or inferred from its files where it states nothing that is read or is passed over.
///
/// # Errors
///
/// Why the codebase has no roots, as the graph says it: a root given under
/// which no file of the codebase stands, or a project's folder found
/// twice, which a tree, listing each path once, never gives.
pub(crate) fn rooted(read: &AsRead, given: &[String]) -> Result<Found, Unfound> {
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    let given: Vec<&str> = given.iter().map(String::as_str).collect();
    let projects: Vec<Project<'_>> = read
        .projects
        .iter()
        .map(|project| Project {
            folder: &project.folder,
            states: match &project.reading {
                Reading::Roots(folders, empty) => States::Roots(
                    folders.iter().map(String::as_str).collect(),
                    match empty {
                        ports::Empty::Dropped => Empty::Dropped,
                        ports::Empty::PassesOver => Empty::PassesOver,
                    },
                ),
                Reading::Nothing => States::Nothing,
                Reading::NotRead => States::NotRead,
                Reading::Invalid(_) => States::Invalid,
            },
        })
        .collect();
    roots(&files, &given, &projects)
}

/// Returns the content of the graph of `read` under `roots`, in their order, ready to freeze, each file of the kind that the graph reads from its path.
///
/// # Errors
///
/// The graph's own, when a path is given twice with two kinds or facts
/// that differ, which a working tree, listing each path once, never gives.
pub(crate) fn linked(read: &AsRead, roots: &[Root]) -> Result<Builder, Twice> {
    let files = read
        .files
        .iter()
        .map(|(path, facts)| Written {
            path,
            kind: kind(path),
            facts,
        })
        .collect();
    link(&Codebase {
        files,
        roots: roots.iter().map(|root| root.folder.as_str()).collect(),
        ..Codebase::default()
    })
}
