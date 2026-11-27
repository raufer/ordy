// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase, kept by project: given, or each project's own, stated or inferred from its files, each with its source, with the stated roots dropped and why a project is passed over (1.15 to 1.20 and 1.32 of `docs/spec/graph.md`).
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
    /// order stated.
    Roots(Vec<&'given str>),
    /// Its layout, in a form that this version does not read (1.31).
    NotRead,
    /// The file is invalid (1.30).
    Invalid,
}

/// A root that a project's file states, dropped: no file of the codebase
/// stands under it, so that it would name nothing, and nothing else
/// changes (1.32 of `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dropped {
    /// The project's folder: a path from the top, or [`TOP`] for the top
    /// itself.
    pub project: String,
    /// The root dropped: the path of a folder from the top.
    pub root: String,
}

/// Why a project is passed over: its file gives no roots to judge, and
/// its root is inferred (1.19).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// Its file states its layout in a form that this version does not
    /// read.
    NotRead,
    /// Its file is invalid.
    Invalid,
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

/// A project as its roots are found: the roots that it gives, the roots
/// that its file states and that are dropped, and why it is passed over,
/// where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rooted {
    /// The project's folder: a path from the top, or [`TOP`] for the top
    /// itself.
    pub project: String,
    /// The roots that the project gives, in its order, each once: those
    /// that its file states and under which a file stands, each stated;
    /// or, where there is none, the one inferred from its own files. A
    /// root that an earlier project gives too is listed here all the
    /// same.
    pub roots: Vec<Root>,
    /// The roots that its file states and that are dropped, in the order
    /// stated.
    pub dropped: Vec<String>,
    /// Why the project is passed over; none where it is not.
    pub passed: Option<Why>,
}

/// What finding a codebase's roots gives: the roots as they were given,
/// or each project with what it gives. The codebase's roots in their
/// order, the stated roots dropped and the projects passed over are each
/// read from it, by [`Found::roots`], [`Found::dropped`] and
/// [`Found::passed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The roots that were given, in the order given, each once: nothing
    /// is stated or inferred beside them, and no project is read.
    Given(Vec<String>),
    /// Each project, the top first and then in the order of their paths,
    /// with the roots that it gives.
    Projects(Vec<Rooted>),
}

impl Found {
    /// Returns the codebase's roots, in their order, each with its
    /// source: those given; or each project's in turn, a folder that is
    /// found twice being one root, at its first place and with the source
    /// that it has there.
    #[must_use]
    pub fn roots(&self) -> Vec<Root> {
        match self {
            Self::Given(folders) => folders
                .iter()
                .map(|folder| Root {
                    folder: folder.clone(),
                    source: Source::Given,
                })
                .collect(),
            Self::Projects(projects) => {
                let mut roots: Vec<Root> = Vec::new();
                for root in projects.iter().flat_map(|project| &project.roots) {
                    if !roots.iter().any(|held| held.folder == root.folder) {
                        roots.push(root.clone());
                    }
                }
                roots
            }
        }
    }

    /// Returns the stated roots dropped, each with its project, in the
    /// order of the projects and then in the order stated; none where
    /// roots were given.
    #[must_use]
    pub fn dropped(&self) -> Vec<Dropped> {
        match self {
            Self::Given(_) => Vec::new(),
            Self::Projects(projects) => projects
                .iter()
                .flat_map(|rooted| {
                    rooted.dropped.iter().map(|root| Dropped {
                        project: rooted.project.clone(),
                        root: root.clone(),
                    })
                })
                .collect(),
        }
    }

    /// Returns the projects passed over, each with why, in the order of
    /// the projects; none where roots were given.
    #[must_use]
    pub fn passed(&self) -> Vec<Passed> {
        match self {
            Self::Given(_) => Vec::new(),
            Self::Projects(projects) => projects
                .iter()
                .filter_map(|rooted| {
                    Some(Passed {
                        project: rooted.project.clone(),
                        why: rooted.passed.clone()?,
                    })
                })
                .collect(),
        }
    }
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

    /// Returns `project` as its roots are found: each root that it states
    /// judged alone, one under which a file stands a root of its own,
    /// once, and one under which none stands dropped; and, where it gives
    /// no root so, the one inferred from its own files, the project
    /// passed over where its file is of a form not read or invalid.
    fn rooted(&self, project: &Project<'_>) -> Rooted {
        let mut rooted = Rooted {
            project: project.folder.to_owned(),
            roots: Vec::new(),
            dropped: Vec::new(),
            passed: None,
        };
        match &project.states {
            States::Nothing => {}
            States::NotRead => rooted.passed = Some(Why::NotRead),
            States::Invalid => rooted.passed = Some(Why::Invalid),
            States::Roots(stated) => {
                let file = joined(project.folder, PYPROJECT);
                for root in stated {
                    if !self.holds(root) {
                        rooted.dropped.push((*root).to_owned());
                    } else if !rooted.roots.iter().any(|held| held.folder == *root) {
                        rooted.roots.push(Root {
                            folder: (*root).to_owned(),
                            source: Source::Stated(file.clone()),
                        });
                    }
                }
            }
        }
        if rooted.roots.is_empty() {
            rooted.roots.push(Root {
                folder: self.inferred(project.folder),
                source: Source::Inferred,
            });
        }
        rooted
    }
}

/// Returns what finding the roots of the codebase of `files` gives.
/// Where any root is `given`, those are the roots, each once, and nothing
/// is stated or inferred beside them. Otherwise each project gives its
/// own, the top first and then `projects` in the order of their paths:
/// the roots that it states, or the one inferred from its own files, its
/// folder `src` where a file of the project stands under it and its own
/// folder otherwise. Each root that a project states is judged alone: one
/// under which a file stands is a root, and one under which none stands
/// is dropped and kept with its project, and changes nothing else. A
/// project's root is inferred where none of the roots that it states
/// holds a file, and where its file is of a form not read or invalid,
/// which passes it over and keeps it with why. The codebase's roots in
/// their order are [`Found::roots`]: a folder that is found twice is one
/// root there, at its first place.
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
/// use ordy_graph::{Found, Project, Root, Rooted, Source, States, roots};
///
/// let files = ["app.py", "lib/src/kit/tool.py", "lib/tests/test_tool.py"];
/// let lib = Project { folder: "lib", states: States::Nothing };
///
/// let found = roots(&files, &[], &[lib])?;
///
/// let inferred = |folder: &str| Root { folder: folder.to_owned(), source: Source::Inferred };
/// let gives = |project: &str, root: &str| Rooted {
///     project: project.to_owned(),
///     roots: vec![inferred(root)],
///     dropped: Vec::new(),
///     passed: None,
/// };
/// assert_eq!(found, Found::Projects(vec![gives(".", "."), gives("lib", "lib/src")]));
/// assert_eq!(found.roots(), [inferred("."), inferred("lib/src")]);
/// assert!(found.passed().is_empty() && found.dropped().is_empty());
/// # Ok::<(), ordy_graph::Unfound>(())
/// ```
pub fn roots(files: &[&str], given: &[&str], projects: &[Project<'_>]) -> Result<Found, Unfound> {
    let folders = Folders::of(files, projects);
    if let Some(none) = given.iter().find(|root| !folders.holds(root)) {
        return Err(Unfound::Given {
            root: (*none).to_owned(),
        });
    }
    if !given.is_empty() {
        let mut once: Vec<String> = Vec::new();
        for root in given {
            if !once.iter().any(|held| held == root) {
                once.push((*root).to_owned());
            }
        }
        return Ok(Found::Given(once));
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
    let rooted = ordered.into_iter().map(|project| folders.rooted(project));
    Ok(Found::Projects(rooted.collect()))
}

#[cfg(test)]
mod tests;
