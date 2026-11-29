// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the roots of a drawn codebase are found: the lists of given roots and of projects that one is drawn with, the roots that projects give, and paths written again under a second project.

use std::collections::BTreeSet;

use fastrand::Rng;

/// How the roots of a drawn codebase are found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    /// They are given, in this order.
    Given(&'static [&'static str]),
    /// Each project gives its own: the projects' folders, the top first
    /// and then in the order of their paths, each with its roots in its
    /// order.
    Projects(&'static [(&'static str, &'static [&'static str])]),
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
/// projects give, the second after its own; and a project inside a
/// project whose root the outer one gives too.
pub(super) const PROJECTS: [&[(&str, &[&str])]; 6] = [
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
];

/// Returns the roots that `projects` give, in the codebase's order, each
/// once.
pub(super) fn roots_of(projects: &[(&'static str, &'static [&'static str])]) -> Vec<&'static str> {
    let mut roots = Vec::new();
    for root in projects.iter().flat_map(|(_, roots)| roots.iter()) {
        if !roots.contains(root) {
            roots.push(*root);
        }
    }
    roots
}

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
