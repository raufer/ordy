// SPDX-License-Identifier: MIT OR Apache-2.0
//! What finding a codebase's roots gives: the roots as given, or each project with how it is rooted, at the roots that it states, at the one inferred from its files, or passed over, with the stated roots dropped and why (1.15 to 1.20 and 1.32 of `docs/spec/graph.md`).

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

/// How one project is rooted as the roots are found (1.17 to 1.19, 1.32):
/// one of three, and no other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rooted {
    /// At roots that its file states, of which one at least holds a file
    /// (1.17, 1.32).
    Stated {
        /// The first root that its file states and under which a file
        /// stands.
        root: String,
        /// The other roots that it states and under which a file stands,
        /// in the order stated, each once.
        more: Vec<String>,
        /// The roots that it states and that are dropped, in the order
        /// stated, one stated twice dropped twice (1.32).
        dropped: Vec<String>,
    },
    /// At the one root inferred from its own files (1.18): its file
    /// states nothing, or no root that it states holds a file (1.32).
    Inferred {
        /// The root inferred.
        root: String,
        /// The roots that its file states, each dropped, in the order
        /// stated; none where it states nothing.
        dropped: Vec<String>,
    },
    /// At the one root inferred from its own files, the project passed
    /// over (1.19).
    PassedOver {
        /// The root inferred.
        root: String,
        /// Why it is passed over.
        why: Why,
    },
}

/// What finding a codebase's roots gives (1.16 to 1.20, 1.32): the roots
/// as they were given, or each project with how it is rooted. The
/// codebase's roots in their order, the stated roots dropped and the
/// projects passed over are each read from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The roots that were given, in the order given (1.16).
    Given(Vec<String>),
    /// Each project's folder, the top first and then in the order of
    /// their paths, with how the project is rooted (1.17).
    Projects(Vec<(String, Rooted)>),
}

impl Found {
    /// Returns every root that stands in what was found, in its order,
    /// each with its source, a folder as often as it stands: those given;
    /// or each project's in turn, the ones that its file states with that
    /// file as their source (1.16).
    fn listed(&self) -> Vec<Root> {
        let mut listed = Vec::new();
        let mut list = |folder: &String, source: Source| {
            listed.push(Root {
                folder: folder.clone(),
                source,
            });
        };
        match self {
            Self::Given(folders) => {
                for folder in folders {
                    list(folder, Source::Given);
                }
            }
            Self::Projects(projects) => {
                for (project, rooted) in projects {
                    match rooted {
                        Rooted::Stated { root, more, .. } => {
                            let file = joined(project, "pyproject.toml");
                            list(root, Source::Stated(file.clone()));
                            for folder in more {
                                list(folder, Source::Stated(file.clone()));
                            }
                        }
                        Rooted::Inferred { root, .. } | Rooted::PassedOver { root, .. } => {
                            list(root, Source::Inferred);
                        }
                    }
                }
            }
        }
        listed
    }

    /// Returns the codebase's roots, in their order, each with its source
    /// (1.7, 1.16): those given; or each project's in turn. A folder that
    /// stands twice is one root, at its first place (1.20).
    #[must_use]
    pub fn roots(&self) -> Vec<Root> {
        let mut roots: Vec<Root> = Vec::new();
        for root in self.listed() {
            if roots.iter().all(|held| held.folder != root.folder) {
                roots.push(root);
            }
        }
        roots
    }

    /// Returns the stated roots dropped, each with its project, in the
    /// order of the projects and then in the order stated (1.32).
    #[must_use]
    pub fn dropped(&self) -> Vec<Dropped> {
        let Self::Projects(projects) = self else {
            return Vec::new();
        };
        let mut dropped = Vec::new();
        for (project, rooted) in projects {
            let roots = match rooted {
                Rooted::Stated { dropped, .. } | Rooted::Inferred { dropped, .. } => {
                    dropped.clone()
                }
                Rooted::PassedOver { .. } => Vec::new(),
            };
            for root in roots {
                dropped.push(Dropped {
                    project: project.clone(),
                    root,
                });
            }
        }
        dropped
    }

    /// Returns the projects passed over, each with why, in the order of
    /// the projects (1.19).
    #[must_use]
    pub fn passed(&self) -> Vec<Passed> {
        let Self::Projects(projects) = self else {
            return Vec::new();
        };
        let mut passed = Vec::new();
        for (project, rooted) in projects {
            match rooted {
                Rooted::PassedOver { why, .. } => passed.push(Passed {
                    project: project.clone(),
                    why: why.clone(),
                }),
                Rooted::Stated { .. } | Rooted::Inferred { .. } => {}
            }
        }
        passed
    }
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

/// Returns how `project` is rooted (1.17 to 1.19, 1.32), where `inferred` is the root inferred from its own files and `holds` says whether a file stands under a folder: passed over where its file is of a form not read or invalid; at the roots that it states and that hold a file, each once, those that hold none dropped; and at the inferred root where it states nothing, or none that holds a file.
fn rooted(project: &Project, inferred: String, holds: &impl Fn(&str) -> bool) -> Rooted {
    let stated = match &project.states {
        States::NotRead => {
            return Rooted::PassedOver {
                root: inferred,
                why: Why::NotRead,
            };
        }
        States::Invalid => {
            return Rooted::PassedOver {
                root: inferred,
                why: Why::Invalid,
            };
        }
        States::Nothing => Vec::new(),
        States::Roots(stated) => stated.clone(),
    };
    let (held, dropped): (Vec<String>, Vec<String>) =
        stated.into_iter().partition(|root| holds(root));
    let mut once: Vec<String> = Vec::new();
    for root in held {
        if !once.contains(&root) {
            once.push(root);
        }
    }
    match once.split_first() {
        Some((root, more)) => Rooted::Stated {
            root: root.clone(),
            more: more.to_vec(),
            dropped,
        },
        None => Rooted::Inferred {
            root: inferred,
            dropped,
        },
    }
}

/// Returns what finding the roots of the codebase of `files` gives: those
/// `given`, each once, where any is (1.16); and otherwise each of
/// `projects` and the tree's top, in the order of their paths, the top
/// first, with how it is rooted: at the roots that it states, or at the
/// one inferred from its own files, the files under it that stand under
/// no project inside it (1.15, 1.17, 1.18). Each root that a project states is judged alone: one under
/// which a file stands is a root of the project, and one under which none
/// stands is dropped, kept with its project (1.32). A project's root is
/// inferred where no root that it states holds a file, and where its file
/// is of a form not read or invalid, which passes it over and keeps it
/// with why (1.19). The codebase's roots in their order are
/// [`Found::roots`], where a folder that is found twice is one root, at
/// its first place (1.20).
///
/// # Errors
///
/// Returns why the codebase has no roots (1.19): the first root given
/// under which no file of the codebase stands, the top among them where
/// the codebase holds no file.
pub fn roots(files: &[File], given: &[String], projects: &[Project]) -> Result<Found, Unfound> {
    let holds = |folder: &str| files.iter().any(|file| under(folder, file));
    if let Some(none) = given.iter().find(|root| !holds(root)) {
        return Err(Unfound::Given(none.clone()));
    }
    if !given.is_empty() {
        let mut once: Vec<String> = Vec::new();
        for root in given {
            if !once.contains(root) {
                once.push(root.clone());
            }
        }
        return Ok(Found::Given(once));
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
    let mut found = Vec::new();
    for project in &ordered {
        let own = own_files(files, &ordered, project);
        let how = rooted(project, inferred(project, &own), &holds);
        found.push((project.folder.clone(), how));
    }
    Ok(Found::Projects(found))
}
