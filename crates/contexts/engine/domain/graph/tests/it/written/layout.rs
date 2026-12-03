// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the roots of a drawn codebase are found: the lists of given roots and of projects that one is drawn with, the roots that projects give, and paths written again under a second project.

/// The projects of a drawn codebase: each by its folder, with the roots
/// that it gives in its order, in the order in which the codebase lists
/// them.
pub(crate) type Projects = Vec<(String, Vec<String>)>;

use std::collections::BTreeSet;

use fastrand::Rng;

/// How the roots of a drawn codebase are found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    /// They are given, in this order.
    Given(Vec<String>),
    /// Each project gives its own: the projects' folders, in the order
    /// in which the codebase lists them, each with its roots in its
    /// order.
    Projects(Projects),
}

impl Layout {
    /// Returns the roots `roots` as given, in their order.
    pub(super) fn given(roots: &[&str]) -> Self {
        Self::Given(roots.iter().map(|root| (*root).to_owned()).collect())
    }

    /// Returns `projects` as the projects that give the roots, each a
    /// folder with its roots in its order.
    pub(super) fn projects(projects: &[(&str, &[&str])]) -> Self {
        let owned = |(folder, roots): &(&str, &[&str])| {
            let roots = roots.iter().map(|root| (*root).to_owned());
            ((*folder).to_owned(), roots.collect())
        };
        Self::Projects(projects.iter().map(owned).collect())
    }

    /// Returns the roots, in the codebase's order, each once.
    pub(super) fn roots(&self) -> Vec<String> {
        let mut roots: Vec<String> = Vec::new();
        let given: Vec<&String> = match self {
            Self::Given(given) => given.iter().collect(),
            Self::Projects(projects) => projects.iter().flat_map(|(_, roots)| roots).collect(),
        };
        for root in given {
            if !roots.contains(root) {
                roots.push(root.clone());
            }
        }
        roots
    }
}

/// The lists of roots that a codebase is drawn with.
pub(super) const ROOTS: [&[&str]; 8] = [
    &["."],
    &[".", "src"],
    &["src", "."],
    &["src", "lib"],
    &["lib", "src", "."],
    &["src/a", "src"],
    &["a"],
    &["src", "src/ns", "."],
];

/// The projects that a codebase is drawn with: three that each give their
/// own folder; a project inside a project; a root that the top and a
/// project under it both give; one project of two roots; a root that two
/// projects give, the second after its own; a project inside a project
/// whose root the outer one gives too; and two roots that the top and a
/// project each give, in opposite orders, one of them a third project's
/// too.
pub(super) const PROJECTS: [&[(&str, &[&str])]; 7] = [
    &[(".", &["."]), ("lib", &["lib"]), ("src", &["src"])],
    &[(".", &["."]), ("src", &["src"]), ("src/a", &["src/a"])],
    &[(".", &[".", "lib"]), ("lib", &["lib"]), ("src", &["src"])],
    &[(".", &["src", "lib"])],
    &[(".", &["."]), ("lib", &["lib", "src"]), ("src", &["src"])],
    &[
        (".", &["."]),
        ("lib", &["lib"]),
        ("src", &["src", "src/ns"]),
        ("src/ns", &["src/ns"]),
    ],
    &[
        (".", &["src", "lib"]),
        ("lib", &["lib", "src"]),
        ("src", &["src"]),
    ],
];

/// Returns `paths` and, for one in two of them, drawn from `rng`, the same
/// path under the other of `src` and `lib`, or under `src` for a path
/// under neither: so that two projects hold a package, a module or a
/// folder of one name.
pub(super) fn mirrored(rng: &mut Rng, paths: &BTreeSet<String>) -> Vec<String> {
    let mut all = paths.clone();
    for path in paths {
        if rng.bool() {
            continue;
        }
        let other = match path.split_once('/') {
            Some(("src", rest)) => format!("lib/{rest}"),
            Some(("lib", rest)) => format!("src/{rest}"),
            _ => format!("src/{path}"),
        };
        all.insert(other);
    }
    all.into_iter().collect()
}
