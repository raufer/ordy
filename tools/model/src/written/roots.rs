// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase's roots: given, stated by its projects, or inferred from their files, each with its source, the stated roots dropped, and the projects passed over with why (1.15 to 1.20 and 1.32 of `docs/spec/graph.md`).

use crate::graph::File;

use super::codebase::TOP;

/// How a root was found (1.16).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// It was given, by an option or by the engine's own configuration.
    Given,
    /// A project states it, in this file.
    Stated(File),
    /// It was inferred from a project's files.
    Inferred,
}

/// A root, with its source (1.7, 1.16).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Root {
    /// The root: the path of a folder from the top, or [`TOP`].
    pub folder: String,
    /// How it was found.
    pub source: Source,
}

/// What a project's `pyproject.toml` says of where its modules are (1.17,
/// 1.19). The model reads no file: what the file says is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum States {
    /// Nothing: its roots are inferred.
    Nothing,
    /// These roots, each the path of a folder from the tree's top, in the
    /// order stated.
    Roots(Vec<String>),
    /// Its layout, in a form that this version does not read (1.31).
    NotRead,
    /// The file is invalid (1.30).
    Invalid,
}

/// A root that a project's file states, dropped: no file of the codebase
/// stands under it, and nothing else changes (1.32).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dropped {
    /// The project's folder: a path from the top, or [`TOP`].
    pub project: String,
    /// The root dropped: the path of a folder from the top.
    pub root: String,
}

/// Why a project is passed over: its file gives no roots to judge, and its
/// root is inferred (1.19).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// Its file states its layout in a form that this version does not
    /// read (1.31).
    NotRead,
    /// Its file is invalid (1.30).
    Invalid,
}

/// A project passed over, with why (1.19).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Passed {
    /// The project's folder: a path from the top, or [`TOP`].
    pub project: String,
    /// Why it is passed over.
    pub why: Why,
}

/// What finding a codebase's roots gives: the roots, in their order; the
/// stated roots dropped, in the order of their projects' paths and then
/// in the order stated; and the projects passed over, in the order of
/// their paths (1.16 to 1.20).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The roots, each with its source.
    pub roots: Vec<Root>,
    /// The stated roots dropped, each with its project.
    pub dropped: Vec<Dropped>,
    /// The projects passed over, each with why.
    pub passed: Vec<Passed>,
}

/// A project: a folder of the tree that holds a `pyproject.toml`, or the
/// tree's top (1.15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The project's folder: a path from the top, or [`TOP`].
    pub folder: String,
    /// What its file says of where its modules are.
    pub states: States,
}

/// Why a codebase has no roots, and is not read (1.19).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfound {
    /// A root that was given holds no file of the codebase.
    Given(String),
}

/// Returns the path of `part` in `folder`, a path from the tree's top or [`TOP`].
pub(super) fn joined(folder: &str, part: &str) -> String {
    if folder == TOP {
        part.to_owned()
    } else {
        format!("{folder}/{part}")
    }
}

/// Returns whether `file` stands under `folder`.
pub(super) fn under(folder: &str, file: &str) -> bool {
    folder == TOP
        || file
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Returns the root inferred for `project`, whose own files are `own`
/// (1.18): its folder `src`, where a file of the project stands under it;
/// and its own folder otherwise.
fn inferred(project: &Project, own: &[&File]) -> String {
    let src = joined(&project.folder, "src");
    if own.iter().any(|file| under(&src, file)) {
        src
    } else {
        project.folder.clone()
    }
}

/// Returns the files of `files` that are `project`'s own: those under it that stand under no project of `ordered` inside it (1.15).
fn own_files<'f>(files: &'f [File], ordered: &[&Project], project: &Project) -> Vec<&'f File> {
    files
        .iter()
        .filter(|file| {
            ordered
                .iter()
                .filter(|other| under(&other.folder, file))
                .max_by_key(|other| {
                    if other.folder == TOP {
                        0
                    } else {
                        other.folder.len()
                    }
                })
                .is_some_and(|deepest| deepest.folder == project.folder)
        })
        .collect()
}

/// What a project gives as its roots are found (1.17 to 1.19, 1.32).
enum Gives<'p> {
    /// The roots that its file states, those that hold a file and those
    /// that hold none; its root is inferred where the first are none.
    Stated(Vec<&'p String>, Vec<&'p String>),
    /// Nothing that it states: its root is inferred, and where this why is
    /// given, it is passed over.
    Inferred(Option<Why>),
}

/// Returns what `project` gives (1.19, 1.32): each root that it states, judged alone by `holds`; or, where it states none, why it is passed over, its file of a form not read or invalid, or nothing where it states nothing.
fn gives<'p>(project: &'p Project, holds: &impl Fn(&str) -> bool) -> Gives<'p> {
    match &project.states {
        States::Nothing => Gives::Inferred(None),
        States::NotRead => Gives::Inferred(Some(Why::NotRead)),
        States::Invalid => Gives::Inferred(Some(Why::Invalid)),
        States::Roots(stated) => {
            let (held, unheld) = stated.iter().partition(|root| holds(root));
            Gives::Stated(held, unheld)
        }
    }
}

/// Returns the roots of the codebase of `files`, in their order, each with
/// its source: those `given`, where any is (1.16); and otherwise, for each
/// of `projects` and for the tree's top, in the order of their paths, the
/// top first, the roots that it states, or the one inferred from its own
/// files, the files under it that stand under no project inside it (1.15,
/// 1.17, 1.18). A folder that is found twice is one root, at its first
/// place (1.20). Each root that a project states is judged alone: one under
/// which a file stands is a root, and one under which none stands is
/// dropped, kept with its project (1.32). A project's root is inferred where
/// no root that it states holds a file, and where its file is of a form not
/// read or invalid, which passes it over and keeps it with why (1.19).
///
/// # Errors
///
/// Returns why the codebase has no roots (1.19): the first root given
/// under which no file of the codebase stands, the top among them where
/// the codebase holds no file.
pub fn roots(files: &[File], given: &[String], projects: &[Project]) -> Result<Found, Unfound> {
    let holds = |folder: &str| files.iter().any(|file| under(folder, file));
    let mut found: Vec<Root> = Vec::new();
    let mut add = |folder: &str, source: Source| {
        if !found.iter().any(|root| root.folder == folder) {
            found.push(Root {
                folder: folder.to_owned(),
                source,
            });
        }
    };
    if let Some(none) = given.iter().find(|root| !holds(root)) {
        return Err(Unfound::Given(none.clone()));
    }
    for root in given {
        add(root, Source::Given);
    }
    let (mut dropped, mut passed): (Vec<Dropped>, Vec<Passed>) = (Vec::new(), Vec::new());
    if !given.is_empty() {
        return Ok(Found {
            roots: found,
            dropped,
            passed,
        });
    }
    let top = Project {
        folder: TOP.to_owned(),
        states: States::Nothing,
    };
    let mut ordered: Vec<&Project> = projects.iter().collect();
    if !projects.iter().any(|project| project.folder == TOP) {
        ordered.push(&top);
    }
    ordered.sort_by_key(|project| (project.folder != TOP, project.folder.clone()));
    for project in &ordered {
        let own = own_files(files, &ordered, project);
        match gives(project, &holds) {
            Gives::Stated(held, unheld) => {
                let file = joined(&project.folder, "pyproject.toml");
                for root in &held {
                    add(root, Source::Stated(file.clone()));
                }
                dropped.extend(unheld.into_iter().map(|root| Dropped {
                    project: project.folder.clone(),
                    root: root.clone(),
                }));
                if held.is_empty() {
                    add(&inferred(project, &own), Source::Inferred);
                }
            }
            Gives::Inferred(why) => {
                if let Some(why) = why {
                    passed.push(Passed {
                        project: project.folder.clone(),
                        why,
                    });
                }
                add(&inferred(project, &own), Source::Inferred);
            }
        }
    }
    Ok(Found {
        roots: found,
        dropped,
        passed,
    })
}
