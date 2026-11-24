// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of the codebase as read, given or found in its projects, and the codebase linked under them into the content of a graph.

use graph::{Builder, Codebase, Project, Root, States, Twice, Unfound, Written, kind, link, roots};

use ports::Reading;

use super::read::AsRead;

/// Returns the roots of `read`, in their order: `given`, each the path of a folder from the top, where any is given; else each project's own, stated by its file or inferred from its files where it states nothing that is read.
///
/// # Errors
///
/// Why the codebase has no roots, as the graph says it: a root given or
/// stated under which no file of the codebase stands; a project whose
/// file cannot be read; or a project's folder found twice, which a tree,
/// listing each path once, never gives.
pub(crate) fn rooted(read: &AsRead, given: &[String]) -> Result<Vec<Root>, Unfound> {
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    let given: Vec<&str> = given.iter().map(String::as_str).collect();
    let projects: Vec<Project<'_>> = read
        .projects
        .iter()
        .map(|project| Project {
            folder: &project.folder,
            states: match &project.reading {
                Reading::Roots(folders) => {
                    States::Roots(folders.iter().map(String::as_str).collect())
                }
                Reading::Nothing | Reading::NotRead => States::Nothing,
                Reading::Unread(_) => States::Unread,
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
