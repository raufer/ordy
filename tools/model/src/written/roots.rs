// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase's roots: given, stated by its projects, or inferred from their files, each with its source (1.15 to 1.20 of `docs/spec/graph.md`).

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
    /// Something that cannot be read from the file.
    Unread,
}

/// A project: a folder of the tree that holds a `pyproject.toml`, or the
/// tree's top (1.15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The project's folder: a path from the top, or [`TOP`].
    pub folder: String,
    /// The project's name, where its file gives one.
    pub name: Option<String>,
    /// What its file says of where its modules are.
    pub states: States,
}

/// Why a codebase has no roots, and is not read (1.19).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfound {
    /// A root that was given holds no file of the codebase.
    Given(String),
    /// A root that a project states holds no file of the codebase.
    Stated {
        /// The project's folder.
        project: String,
        /// The root.
        root: String,
    },
    /// What a project states of its roots cannot be read.
    Unread(String),
}

/// Returns the path of `part` in `folder`.
fn joined(folder: &str, part: &str) -> String {
    if folder == TOP {
        part.to_owned()
    } else {
        format!("{folder}/{part}")
    }
}

/// Returns whether `file` stands under `folder`.
fn under(folder: &str, file: &str) -> bool {
    folder == TOP
        || file
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Returns the roots inferred for `project`, whose own files are `own`, in
/// their order (1.18): its folder `src`, where a file of the project stands
/// under it; its folder of the project's name, where a file of the project
/// stands under it and it holds no `__init__.py`; and its own folder.
fn inferred(project: &Project, own: &[&File]) -> Vec<String> {
    let holds = |folder: &str| own.iter().any(|file| under(folder, file));
    let src = joined(&project.folder, "src");
    let named = project
        .name
        .as_ref()
        .map(|name| joined(&project.folder, name))
        .filter(|named| {
            holds(named)
                && !own
                    .iter()
                    .any(|file| **file == format!("{named}/__init__.py"))
        });
    [
        Some(src).filter(|src| holds(src)),
        named,
        Some(project.folder.clone()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Returns the roots of the codebase of `files`, in their order, each with
/// its source: those `given`, where any is (1.16); and otherwise, for each
/// of `projects` and for the tree's top, in the order of their paths, the
/// top first, the roots that it states, or those inferred from its own
/// files, the files under it that stand under no project inside it (1.15,
/// 1.17, 1.18). A folder that is found twice is one root, at its first
/// place (1.20).
///
/// # Errors
///
/// Returns why the codebase has no roots (1.19): the first root, given or
/// stated, under which no file of the codebase stands, or the first
/// project whose roots cannot be read.
pub fn roots(files: &[File], given: &[String], projects: &[Project]) -> Result<Vec<Root>, Unfound> {
    let holds = |folder: &str| folder == TOP || files.iter().any(|file| under(folder, file));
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
    if !given.is_empty() {
        return Ok(found);
    }
    let top = Project {
        folder: TOP.to_owned(),
        name: None,
        states: States::Nothing,
    };
    let mut ordered: Vec<&Project> = projects.iter().collect();
    if !projects.iter().any(|project| project.folder == TOP) {
        ordered.push(&top);
    }
    ordered.sort_by_key(|project| (project.folder != TOP, project.folder.clone()));
    for project in &ordered {
        let own: Vec<&File> = files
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
            .collect();
        match &project.states {
            States::Unread => return Err(Unfound::Unread(project.folder.clone())),
            States::Roots(stated) => {
                for root in stated {
                    if !holds(root) {
                        return Err(Unfound::Stated {
                            project: project.folder.clone(),
                            root: root.clone(),
                        });
                    }
                    add(
                        root,
                        Source::Stated(joined(&project.folder, "pyproject.toml")),
                    );
                }
            }
            States::Nothing => {
                for root in inferred(project, &own) {
                    add(&root, Source::Inferred);
                }
            }
        }
    }
    Ok(found)
}
