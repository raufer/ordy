// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of the codebase as read, given or found in its projects, and the codebase linked under them into the content of a graph.

use graph::{
    Builder, Codebase, Found, Project, StatedRoot, Statements, States, Twice, Unfound, Written,
    kind, link, roots,
};

use ports::Reading;

use super::kept::LAZY;
use super::read::{AsRead, Stated};

/// Holds what linking found beyond the graph's content: the roots found, and what the statements name outside the codebase, counted by statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Linked {
    /// The roots found: those given, or each project with how it is rooted, from which the codebase's roots, the stated roots dropped and the projects passed over are read.
    pub(crate) found: Found,
    /// What the statements name outside the codebase.
    pub(crate) statements: Statements,
}

/// Returns the roots found for a codebase of the files `files`, by their paths, whose projects' files state what `projects` hold: `given`, each the path of a folder from the top, where any is given; else each project with how it is rooted, at the roots that its file states, each judged by the path that the reading gives for it, or at the one inferred from its files where each root that it states is dropped or it is passed over.
///
/// # Errors
///
/// Why the codebase has no roots, as the graph says it: a root given under
/// which no file of the codebase stands, or a project's folder found
/// twice, which a tree, listing each path once, never gives.
pub(crate) fn roots_found(
    files: &[&str],
    projects: &[Stated],
    given: &[String],
) -> Result<Found, Unfound> {
    let given: Vec<&str> = given.iter().map(String::as_str).collect();
    let projects: Vec<Project<'_>> = projects
        .iter()
        .map(|project| Project {
            folder: &project.folder,
            states: match &project.reading {
                Reading::Roots(stated) => {
                    // The port's value and the graph's hold one rule, a path judged at or under its root, so each of a reading's roots is made here.
                    let judged =
                        |one: &ports::StatedRoot| StatedRoot::judged_by(one.root(), one.judged());
                    States::Roots(stated.iter().filter_map(judged).collect())
                }
                Reading::Nothing => States::Nothing,
                Reading::NotRead(_) => States::NotRead,
                Reading::Invalid(_) => States::Invalid,
            },
        })
        .collect();
    roots(files, &given, &projects)
}

/// Returns the content of the graph of `read` under the roots that `found` holds, each file's names read on the orders of the roots that are allowed for it, ready to freeze, each file of the kind that the graph reads from its path.
///
/// # Errors
///
/// The graph's own, when a path is given twice with two kinds or facts
/// that differ, which a working tree, listing each path once, never gives.
pub(crate) fn linked(read: &AsRead, found: &Found) -> Result<Builder, Twice> {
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
        found,
        lazy: LAZY,
    })
}
