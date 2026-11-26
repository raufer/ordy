// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase, each with its source: given, stated by a project, or inferred from a project's files, the stated roots dropped, and the projects passed over with why (1.15 to 1.20 of `docs/spec/graph.md`).
//!
//! Nothing here reads a file: the codebase's files are given by their
//! paths, each project by its folder, and what a project's
//! `pyproject.toml` says of its roots is given with the project.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::link::TOP;

/// The file that makes a folder a project, and that states its roots.
const PYPROJECT: &str = "pyproject.toml";

/// How a root was found.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// It was given, by an option or by the engine's own configuration.
    Given,
    /// A project states it, in the file at this path.
    Stated(String),
    /// It was inferred from a project's files.
    Inferred,
}

/// A root, with its source.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Root {
    /// The root: the path of a folder from the top, or [`TOP`] for the
    /// top itself.
    pub folder: String,
    /// How it was found.
    pub source: Source,
}

/// What a project's `pyproject.toml` says of where its modules are, as
/// whoever read the file gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum States<'given> {
    /// Nothing, or the project has no such file: its root is inferred.
    #[default]
    Nothing,
    /// These roots, each the path of a folder from the tree's top, in the
    /// order stated, and what becomes of one under which no file stands.
    Roots(Vec<&'given str>, Empty),
    /// Its layout, in a form that this version does not read (1.31).
    NotRead,
    /// The file is invalid (1.30).
    Invalid,
}

/// What becomes of a root that a project's file states and under which no
/// file of the codebase stands, as the project's build does with that
/// folder (1.19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Empty {
    /// It is dropped where another stated root is taken, and the project
    /// keeps its others: the build gives it no module and builds the
    /// others; where none is taken, the project is passed over.
    Dropped,
    /// The project is passed over, as every key but setuptools' `where`
    /// and hatchling's has it: its build refuses such a folder, or the key
    /// states one root alone.
    PassesOver,
}

/// A root that a project's file states, dropped: no file of the codebase
/// stands under it, and the project keeps its other stated roots.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dropped {
    /// The project's folder: a path from the top, or [`TOP`] for the top
    /// itself.
    pub project: String,
    /// The root dropped: the path of a folder from the top.
    pub root: String,
}

/// Why a project is passed over: its root is inferred, and none that its
/// file states is taken (1.19).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// Its file states its layout in a form that this version does not
    /// read.
    NotRead,
    /// Its file is invalid.
    Invalid,
    /// A root that its file states holds no file of the codebase: the
    /// first such root, in the order stated.
    Empty(String),
}

/// A project passed over, with why.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Passed {
    /// The project's folder: a path from the top, or [`TOP`] for the top
    /// itself.
    pub project: String,
    /// Why it is passed over.
    pub why: Why,
}

/// What finding a codebase's roots gives: the roots, in their order, each
/// with its source; the stated roots dropped, in the order of their
/// projects' paths, the top first, and then in the order stated; and the
/// projects passed over, in the order of their paths, the top first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The roots.
    pub roots: Vec<Root>,
    /// The stated roots dropped.
    pub dropped: Vec<Dropped>,
    /// The projects passed over.
    pub passed: Vec<Passed>,
}

/// A project: a folder of the tree that holds a `pyproject.toml`. The
/// tree's top is a project whether it is given as one or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project<'given> {
    /// The project's folder: a path from the top, or [`TOP`] for the top
    /// itself.
    pub folder: &'given str,
    /// What its file says of where its modules are.
    pub states: States<'given>,
}

/// Why a codebase has no roots, and is not read: nothing is inferred in
/// the place of a root that was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfound {
    /// A root that was given holds no file of the codebase.
    Given {
        /// The root.
        root: String,
    },
    /// A project's folder is given twice, so that which of the two is
    /// read would depend on the order in which they were given.
    Twice {
        /// The project's folder.
        project: String,
    },
}

impl fmt::Display for Unfound {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Given { root } => write!(
                formatter,
                "The root `{root}` was given, and no file of the codebase stands under it. Give a folder that holds a file that ends in `.py`, or give no root."
            ),
            Self::Twice { project } => write!(
                formatter,
                "The project `{project}` is given twice. Give each project of the tree once."
            ),
        }
    }
}

impl std::error::Error for Unfound {}

/// Returns the path of `part` in `folder`.
fn joined(folder: &str, part: &str) -> String {
    if folder == TOP {
        part.to_owned()
    } else {
        format!("{folder}/{part}")
    }
}

/// The folders of a codebase: those under which a file stands, and, for
/// each project, whether a file of its own stands under its `src`.
struct Folders<'given> {
    /// Every folder under which a file of the codebase stands.
    holding: BTreeSet<&'given str>,
    /// Whether the codebase holds a file.
    any: bool,
    /// For each project's folder, whether a file of the project stands
    /// under its folder `src`.
    with_src: BTreeMap<&'given str, bool>,
}

impl<'given> Folders<'given> {
    /// Returns the folders of the codebase of `files`, with `projects`
    /// and the top as its projects. A file is of the deepest project that
    /// it stands under.
    fn of(files: &[&'given str], projects: &[Project<'given>]) -> Self {
        let mut with_src: BTreeMap<&str, bool> = projects
            .iter()
            .map(|project| (project.folder, false))
            .collect();
        with_src.entry(TOP).or_insert(false);
        let mut holding = BTreeSet::new();
        for file in files {
            let above: Vec<&str> = file
                .match_indices('/')
                .filter_map(|(at, _)| file.get(..at))
                .collect();
            holding.extend(above.iter().copied());
            let project = above
                .iter()
                .rev()
                .find(|folder| with_src.contains_key(*folder))
                .map_or(TOP, |folder| *folder);
            let src = joined(project, "src");
            let under_src = above.iter().any(|folder| *folder == src);
            if let Some(found) = with_src.get_mut(project) {
                *found |= under_src;
            }
        }
        Self {
            holding,
            any: !files.is_empty(),
            with_src,
        }
    }

    /// Returns whether a file of the codebase stands under `folder`.
    fn holds(&self, folder: &str) -> bool {
        if folder == TOP {
            self.any
        } else {
            self.holding.contains(folder)
        }
    }

    /// Returns the root inferred for the project at `folder`: its folder
    /// `src`, where a file of the project stands under it, and the
    /// project's own folder otherwise.
    fn inferred(&self, folder: &str) -> String {
        if self.with_src.get(folder).copied().unwrap_or(false) {
            joined(folder, "src")
        } else {
            folder.to_owned()
        }
    }
}

/// What a project gives as the roots are found.
enum Gives<'given> {
    /// Its inferred root.
    Inferred,
    /// The roots that it states and that are taken, and those dropped.
    Stated(Vec<&'given str>, Vec<&'given str>),
    /// Nothing that it states: it is passed over, for this why.
    Passed(Why),
}

/// Returns what `project` gives: the roots that it states, those under which no file of `folders` stands dropped where its build skips them and another is taken; and otherwise why it is passed over: its file of a form not read, its file invalid, or the first root that it states under which no file stands.
fn gives<'given>(project: &Project<'given>, folders: &Folders<'_>) -> Gives<'given> {
    match &project.states {
        States::Nothing => Gives::Inferred,
        States::NotRead => Gives::Passed(Why::NotRead),
        States::Invalid => Gives::Passed(Why::Invalid),
        States::Roots(stated, empty) => {
            let (taken, unheld): (Vec<&str>, Vec<&str>) =
                stated.iter().copied().partition(|root| folders.holds(root));
            match (unheld.first(), empty) {
                (None, _) => Gives::Stated(taken, unheld),
                (Some(_), Empty::Dropped) if !taken.is_empty() => Gives::Stated(taken, unheld),
                (Some(first), Empty::Dropped | Empty::PassesOver) => {
                    Gives::Passed(Why::Empty((*first).to_owned()))
                }
            }
        }
    }
}

/// Returns the roots of the codebase of `files`, in their order, each
/// with its source. Where any root is `given`, those are the roots, and
/// nothing is stated or inferred beside them. Otherwise each project
/// gives its own, the top first and then `projects` in the order of
/// their paths: the roots that it states, or the one inferred from its
/// own files, its folder `src` where a file of the project stands under
/// it and its own folder otherwise. A folder that is found twice is one
/// root, at its first place. A stated root under which no file stands is
/// dropped where the project's build skips it and another stated root is
/// taken, and is kept with its project. A project whose file is of a form
/// not read or invalid, or states a root under which no file stands that
/// is not so dropped, is passed over: its root is inferred, none that it
/// states is taken, and it is kept with why.
///
/// `files` are the codebase's files, each by its path from the top.
///
/// # Errors
///
/// Returns why the codebase has no roots: the first given root under
/// which no file of the codebase stands; or, where none is given, the
/// first project in their order whose folder is given twice.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Project, Root, Source, States, roots};
///
/// let files = ["app.py", "lib/src/kit/tool.py", "lib/tests/test_tool.py"];
/// let lib = Project { folder: "lib", states: States::Nothing };
///
/// let found = roots(&files, &[], &[lib])?;
///
/// let inferred = |folder: &str| Root { folder: folder.to_owned(), source: Source::Inferred };
/// assert_eq!(found.roots, [inferred("."), inferred("lib/src")]);
/// assert!(found.passed.is_empty() && found.dropped.is_empty());
/// # Ok::<(), ordy_graph::Unfound>(())
/// ```
pub fn roots(files: &[&str], given: &[&str], projects: &[Project<'_>]) -> Result<Found, Unfound> {
    let folders = Folders::of(files, projects);
    let mut found: Vec<Root> = Vec::new();
    let mut add = |folder: &str, source: Source| {
        if !found.iter().any(|root| root.folder == folder) {
            let folder = folder.to_owned();
            found.push(Root { folder, source });
        }
    };
    if let Some(none) = given.iter().find(|root| !folders.holds(root)) {
        return Err(Unfound::Given {
            root: (*none).to_owned(),
        });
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
        folder: TOP,
        states: States::Nothing,
    };
    let mut ordered: Vec<&Project<'_>> = projects.iter().collect();
    if !projects.iter().any(|project| project.folder == TOP) {
        ordered.push(&top);
    }
    ordered.sort_by_key(|project| (project.folder != TOP, project.folder));
    let twice = ordered.windows(2).find_map(|pair| match pair {
        [first, second] if first.folder == second.folder => Some(first.folder),
        _ => None,
    });
    if let Some(project) = twice {
        return Err(Unfound::Twice {
            project: project.to_owned(),
        });
    }
    for project in ordered {
        match gives(project, &folders) {
            Gives::Passed(why) => {
                passed.push(Passed {
                    project: project.folder.to_owned(),
                    why,
                });
                add(&folders.inferred(project.folder), Source::Inferred);
            }
            Gives::Stated(taken, unheld) => {
                let file = joined(project.folder, PYPROJECT);
                for root in taken {
                    add(root, Source::Stated(file.clone()));
                }
                dropped.extend(unheld.into_iter().map(|root| Dropped {
                    project: project.folder.to_owned(),
                    root: root.to_owned(),
                }));
            }
            Gives::Inferred => add(&folders.inferred(project.folder), Source::Inferred),
        }
    }
    Ok(Found {
        roots: found,
        dropped,
        passed,
    })
}

#[cfg(test)]
mod tests;
