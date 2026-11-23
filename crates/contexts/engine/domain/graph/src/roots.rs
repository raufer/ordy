// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase, each with its source: given, stated by a project, or inferred from a project's files (1.15 to 1.20 of `docs/spec/graph.md`).
//!
//! Nothing here reads a file: the codebase's files are given by their
//! paths, each project by its folder, and what a project's
//! `pyproject.toml` says of its roots is given with the project.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The root that is the tree's top: every file stands under it.
const TOP: &str = ".";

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
    /// The root: the path of a folder from the top, or `.` for the top.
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
    /// Something that cannot be read from the file.
    Unread,
}

/// A project: a folder of the tree that holds a `pyproject.toml`. The
/// tree's top is a project whether it is given as one or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project<'given> {
    /// The project's folder: a path from the top, or `.` for the top.
    pub folder: &'given str,
    /// What its file says of where its modules are.
    pub states: States<'given>,
}

/// Why a codebase has no roots, and is not read: nothing is inferred in
/// the place of a root that was given or stated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfound {
    /// A root that was given holds no file of the codebase.
    Given {
        /// The root.
        root: String,
    },
    /// A root that a project states holds no file of the codebase.
    Stated {
        /// The project's folder.
        project: String,
        /// The root.
        root: String,
    },
    /// What a project states of its roots cannot be read from its file.
    Unread {
        /// The project's folder.
        project: String,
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
            Self::Stated { project, root } => write!(
                formatter,
                "The project `{project}` states the root `{root}`, and no file of the codebase stands under it. Mend the project's `{PYPROJECT}`, or give the roots."
            ),
            Self::Unread { project } => write!(
                formatter,
                "What the project `{project}` states of its roots cannot be read from its `{PYPROJECT}`. Give the roots."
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

/// Returns the roots of the codebase of `files`, in their order, each
/// with its source. Where any root is `given`, those are the roots, and
/// nothing is stated or inferred beside them. Otherwise each project
/// gives its own, the top first and then `projects` in the order of
/// their paths: the roots that it states, or the one inferred from its
/// own files, its folder `src` where a file of the project stands under
/// it and its own folder otherwise. A folder that is found twice is one
/// root, at its first place.
///
/// `files` are the codebase's files, each by its path from the top.
///
/// # Errors
///
/// Returns why the codebase has no roots: the first given root under
/// which no file of the codebase stands; or, where none is given, the
/// first project in their order whose folder is given twice; or else the
/// first project that states a root under which no file stands, or whose
/// roots cannot be read.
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
/// assert_eq!(found, [inferred("."), inferred("lib/src")]);
/// # Ok::<(), ordy_graph::Unfound>(())
/// ```
pub fn roots(
    files: &[&str],
    given: &[&str],
    projects: &[Project<'_>],
) -> Result<Vec<Root>, Unfound> {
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
    if !given.is_empty() {
        return Ok(found);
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
        match &project.states {
            States::Unread => {
                return Err(Unfound::Unread {
                    project: project.folder.to_owned(),
                });
            }
            States::Roots(stated) => {
                let file = joined(project.folder, PYPROJECT);
                for root in stated {
                    if !folders.holds(root) {
                        return Err(Unfound::Stated {
                            project: project.folder.to_owned(),
                            root: (*root).to_owned(),
                        });
                    }
                    add(root, Source::Stated(file.clone()));
                }
            }
            States::Nothing => add(&folders.inferred(project.folder), Source::Inferred),
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
