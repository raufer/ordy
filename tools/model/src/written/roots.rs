// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase's roots: given, stated by its projects, or inferred from their files, each with its source, the stated roots dropped, and the projects passed over with why (1.15 to 1.20 of `docs/spec/graph.md`).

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
    /// order stated, and what becomes of one under which no file stands.
    Roots(Vec<String>, Empty),
    /// Its layout, in a form that this version does not read (1.31).
    NotRead,
    /// The file is invalid (1.30).
    Invalid,
}

/// What becomes of a root that a project's file states and under which no
/// file of the codebase stands, as the project's build does with that
/// folder (1.19, 1.25 to 1.28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Empty {
    /// It is dropped where another stated root is taken, and the project
    /// keeps its others: the build gives it no module and builds the
    /// others, as setuptools' `where` and hatchling's keys are built; where
    /// none is taken, the project is passed over.
    Dropped,
    /// The project is passed over, as every key but setuptools' `where`
    /// and hatchling's has it: its build refuses such a folder, or the key
    /// states one root alone.
    PassesOver,
}

/// A root that a project's file states, dropped: no file of the codebase
/// stands under it, and the project keeps its other stated roots (1.19).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dropped {
    /// The project's folder: a path from the top, or [`TOP`].
    pub project: String,
    /// The root dropped: the path of a folder from the top.
    pub root: String,
}

/// Why a project is passed over: its roots are inferred, and none that its
/// file states is taken (1.19).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// Its file states its layout in a form that this version does not
    /// read (1.31).
    NotRead,
    /// Its file is invalid (1.30).
    Invalid,
    /// A root that its file states holds no file of the codebase: the
    /// first such root, in the order stated.
    Empty(String),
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

/// What a project gives as its roots are found (1.17 to 1.19).
enum Gives<'p> {
    /// Its inferred root.
    Inferred,
    /// The roots that it states and that are taken, and those dropped.
    Stated(Vec<&'p String>, Vec<&'p String>),
    /// Nothing that it states: it is passed over, for this why.
    Passed(Why),
}

/// Returns what `project` gives (1.19): the roots that it states, those under which no file stands, as `holds` says, dropped where its build skips them and another is taken; and otherwise why it is passed over: its file of a form not read, its file invalid, or the first root that it states under which no file stands.
fn gives<'p>(project: &'p Project, holds: &impl Fn(&str) -> bool) -> Gives<'p> {
    match &project.states {
        States::Nothing => Gives::Inferred,
        States::NotRead => Gives::Passed(Why::NotRead),
        States::Invalid => Gives::Passed(Why::Invalid),
        States::Roots(stated, empty) => {
            let (taken, unheld): (Vec<&String>, Vec<&String>) =
                stated.iter().partition(|root| holds(root));
            match (unheld.first(), empty) {
                (None, _) => Gives::Stated(taken, unheld),
                (Some(_), Empty::Dropped) if !taken.is_empty() => Gives::Stated(taken, unheld),
                (Some(first), Empty::Dropped | Empty::PassesOver) => {
                    Gives::Passed(Why::Empty((*first).clone()))
                }
            }
        }
    }
}

/// Returns the roots of the codebase of `files`, in their order, each with
/// its source: those `given`, where any is (1.16); and otherwise, for each
/// of `projects` and for the tree's top, in the order of their paths, the
/// top first, the roots that it states, or the one inferred from its own
/// files, the files under it that stand under no project inside it (1.15,
/// 1.17, 1.18). A folder that is found twice is one root, at its first
/// place (1.20). A stated root under which no file stands is dropped where
/// the project's build skips it and another is taken, and kept with its
/// project; a project whose file is of a form not read or invalid, or
/// states a root under which no file stands that is not so dropped, is
/// passed over: its root is inferred, and it is kept with why (1.19).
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
            Gives::Passed(why) => {
                passed.push(Passed {
                    project: project.folder.clone(),
                    why,
                });
                add(&inferred(project, &own), Source::Inferred);
            }
            Gives::Stated(taken, unheld) => {
                for root in taken {
                    add(
                        root,
                        Source::Stated(joined(&project.folder, "pyproject.toml")),
                    );
                }
                dropped.extend(unheld.into_iter().map(|root| Dropped {
                    project: project.folder.clone(),
                    root: root.clone(),
                }));
            }
            Gives::Inferred => add(&inferred(project, &own), Source::Inferred),
        }
    }
    Ok(Found {
        roots: found,
        dropped,
        passed,
    })
}
