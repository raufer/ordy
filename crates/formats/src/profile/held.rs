// SPDX-License-Identifier: MIT OR Apache-2.0
//! What holds across the lists of one part of a profile, once each is read: the list by project against the other lists of the roots (2.10 of `docs/spec/profile.md`), and the counts of the imports against each other (2.11).

use super::imports::Imports;
use super::parts::{DroppedRoot, RootSource, Roots, UsedRoot};
use super::projects::Project;
use super::read::{ProfileError, refuse};

/// The list by project, by its path in a profile.
const BY_PROJECT: &str = "roots.by_project";

/// A check of the flat lists of the roots against one project of the list by project.
type Held = fn(&Roots, &Project) -> bool;

/// Returns whether `project`'s `used` holds, as it is written, each root of `roots.used` that the project's `file` states.
///
/// No list's truncation stops this: a root that the file states stands
/// in `roots.used` no earlier than in the project's own list, since each
/// root of the project that an earlier project has first is a root that
/// stands before it in `roots.used`; so a root that `roots.used` names is
/// one that the project names.
fn holds_used(roots: &Roots, project: &Project) -> bool {
    let stated = |root: &&UsedRoot| matches!(&root.source, RootSource::Stated { file } if Some(file) == project.file.as_ref());
    roots
        .used
        .items()
        .iter()
        .filter(stated)
        .all(|root| project.used.items().contains(root))
}

/// Returns whether the roots of `roots.dropped` that name `project`'s `file` are, in their order, the first roots of the project's `dropped`, each as it is written.
///
/// No list's truncation stops this either: `roots.dropped` holds each
/// file's roots together, in the order stated, so those that it names of
/// one file are the first of that file's, and they are 100 at most, as
/// many as a truncated list of the project names.
fn holds_dropped(roots: &Roots, project: &Project) -> bool {
    let named: Vec<&DroppedRoot> = roots
        .dropped
        .items()
        .iter()
        .filter(|dropped| Some(&dropped.file) == project.file.as_ref())
        .collect();
    named.len() <= project.dropped.items().len()
        && named
            .iter()
            .zip(project.dropped.items())
            .all(|(named, drops)| *named == drops)
}

/// Returns whether each project of `roots.passed_over` that names `project`'s `file` carries the `why` and the `detail` that the project carries.
fn holds_passed(roots: &Roots, project: &Project) -> bool {
    roots
        .passed_over
        .items()
        .iter()
        .filter(|passed| Some(&passed.file) == project.file.as_ref())
        .all(|passed| project.why.as_ref() == Some(&passed.why))
}

/// Returns whether a root of `roots.used` that `roots` names is given.
fn given(roots: &Roots) -> bool {
    roots
        .used
        .items()
        .iter()
        .any(|root| root.source == RootSource::Given)
}

/// Returns whether no project of the list counts more roots in its `used` than `roots.used` counts: each root of a project is a root of the codebase.
fn within(roots: &Roots) -> bool {
    roots
        .by_project
        .items()
        .iter()
        .all(|project| project.used.total() <= roots.used.total())
}

/// Returns whether the totals of `roots` are those that its projects add up to: where the list by project names every project, as many roots dropped and as many projects passed over, and, where no root is given, no more roots than the projects' `used` count together; where it is truncated, no fewer of each of the first two than the projects named count.
fn adds_up(roots: &Roots) -> bool {
    let projects = roots.by_project.items();
    let dropped: u128 = projects
        .iter()
        .map(|project| u128::from(project.dropped.total()))
        .sum();
    let passed = projects
        .iter()
        .filter(|project| project.why.is_some())
        .count();
    let passed = u128::try_from(passed).unwrap_or(u128::MAX);
    let own: u128 = projects
        .iter()
        .map(|project| u128::from(project.used.total()))
        .sum();
    let (dropped_total, passed_total) = (
        u128::from(roots.dropped.total()),
        u128::from(roots.passed_over.total()),
    );
    if roots.by_project.truncated() {
        dropped <= dropped_total && passed <= passed_total
    } else {
        dropped == dropped_total
            && passed == passed_total
            && (given(roots) || u128::from(roots.used.total()) <= own)
    }
}

/// Returns whether each item that a flat list of `roots` names with a file names the `file` of a project of the list, where the list names every project: each `stated` root of `roots.used`, each root of `roots.dropped` and each project of `roots.passed_over`.
fn named(roots: &Roots) -> bool {
    if roots.by_project.truncated() {
        return true;
    }
    let listed = |file: &String| {
        roots
            .by_project
            .items()
            .iter()
            .any(|project| project.file.as_ref() == Some(file))
    };
    let used = roots.used.items().iter().all(|root| match &root.source {
        RootSource::Stated { file } => listed(file),
        RootSource::Given | RootSource::Inferred => true,
    });
    let dropped = roots.dropped.items().iter().map(|dropped| &dropped.file);
    let passed = roots.passed_over.items().iter().map(|passed| &passed.file);
    used && dropped.chain(passed).all(listed)
}

/// Returns whether the roots of `roots.used` that are not given are the projects' own roots, as far as the list by project shows them: the roots of each project's `used`, taken in the list's order, each folder once, at its first place and as it is written there.
///
/// The list names its first projects in the order in which the roots
/// are found, so the roots that its projects name, up to and with the
/// first project that does not name every root of its own, are the
/// codebase's first roots, in their order. `roots.used` names its first
/// roots too: so the two agree root by root as far as both go, and where
/// `roots.used` names every root it goes as far as they do. Where the
/// list names every project and each names every root of its own, they
/// are every root of the codebase: `roots.used` counts as many, and
/// names the first of them.
fn first_found(roots: &Roots) -> bool {
    let mut shown: Vec<&UsedRoot> = Vec::new();
    let mut every = !roots.by_project.truncated();
    for project in roots.by_project.items() {
        for root in project.used.items() {
            if shown.iter().all(|held| held.folder != root.folder) {
                shown.push(root);
            }
        }
        if project.used.truncated() {
            every = false;
            break;
        }
    }
    let named: Vec<&UsedRoot> = roots
        .used
        .items()
        .iter()
        .filter(|root| root.source != RootSource::Given)
        .collect();
    if every {
        let counted = given(roots) || u64::try_from(shown.len()).ok() == Some(roots.used.total());
        return counted && named.iter().eq(shown.iter().take(named.len()));
    }
    let agree = named
        .iter()
        .zip(&shown)
        .all(|(named, shown)| named == shown);
    agree && (roots.used.truncated() || named.len() >= shown.len())
}

/// Returns `Ok` where the list by project of `roots` contradicts none of its other lists, as 2.10 of `docs/spec/profile.md` lists what a reader refuses.
///
/// # Errors
///
/// The refusal of the first of these that does not hold, in this order:
/// no project, no root dropped and no project passed over beside a root
/// that is given; each root of `roots.used` that the `file` of a project
/// named states, in that project's `used` as it is written; the roots of
/// `roots.dropped` that name such a `file`, as the first of that
/// project's `dropped`; each project of `roots.passed_over` that names
/// such a `file`, with that project's `why` and `detail`; no project
/// with more roots than `roots.used` counts; the totals that the
/// projects add up to; where the list names every project, no item of a
/// flat list with the `file` of none of them; the roots of `roots.used`
/// as the projects' own, in the list's order, as far as the list shows
/// them, whatever is truncated.
pub(super) fn roots(roots: &Roots) -> Result<(), ProfileError> {
    let beside =
        roots.by_project.total() > 0 || roots.dropped.total() > 0 || roots.passed_over.total() > 0;
    if given(roots) && beside {
        return Err(refuse(
            "roots",
            "no project, no root dropped and no project passed over beside a root that is `given`",
        ));
    }
    let projects = roots.by_project.items();
    let checks: [(Held, &'static str); 3] = [
        (
            holds_used,
            "each root of `roots.used` that a project's `file` states, held by that project's `used` as it is written",
        ),
        (
            holds_dropped,
            "the roots of `roots.dropped` that name a project's `file`, in their order, as the first roots of that project's `dropped`",
        ),
        (
            holds_passed,
            "each project of `roots.passed_over` that names a project's `file`, with the `why` and the `detail` that this project carries",
        ),
    ];
    for (holds, expected) in checks {
        if !projects.iter().all(|project| holds(roots, project)) {
            return Err(refuse(BY_PROJECT, expected));
        }
    }
    if !within(roots) {
        return Err(refuse(
            BY_PROJECT,
            "projects none of whose `used` counts more roots than `roots.used` counts",
        ));
    }
    if !adds_up(roots) {
        return Err(refuse(
            BY_PROJECT,
            "projects that drop together as many roots as `roots.dropped` counts, of which as many carry `why` as `roots.passed_over` counts, and whose `used` count together as many roots as `roots.used` counts or more",
        ));
    }
    if !named(roots) {
        return Err(refuse(
            BY_PROJECT,
            "a project for the `file` of each `stated` root of `roots.used`, of each root of `roots.dropped` and of each project of `roots.passed_over`, where the list names every project",
        ));
    }
    if !first_found(roots) {
        return Err(refuse(
            BY_PROJECT,
            "the roots of `roots.used` that are not `given` as the projects' own roots, taken in the list's order, each folder once, as the first project that has it writes it",
        ));
    }
    Ok(())
}

/// Returns `Ok` where the counts of `imports` hold together (2.11 of `docs/spec/profile.md`).
///
/// # Errors
///
/// The refusal of the first of these that does not hold: statements that
/// name an external package exactly where there is a package; the two
/// totals of the standard library within what the packages can hold; and
/// statements that write a missing import exactly where there is one.
pub(super) fn imports(imports: &Imports) -> Result<(), ProfileError> {
    let external = &imports.external;
    let packages = &external.packages;
    if (external.statements == 0) != (packages.total() == 0) {
        return Err(refuse(
            "imports.external",
            "statements that name an external package exactly where there is a package",
        ));
    }
    let library = external.standard_library;
    let marked = || {
        packages
            .items()
            .iter()
            .filter(|package| package.standard_library)
    };
    let named = u64::try_from(marked().count()).unwrap_or(u64::MAX);
    let unnamed = packages.total().saturating_sub(packages.count());
    let most = marked()
        .map(|package| package.statements)
        .max()
        .unwrap_or(0);
    let together: u128 = marked().map(|package| u128::from(package.statements)).sum();
    let holds = library.statements <= external.statements
        && (library.packages == 0) == (library.statements == 0)
        && library.packages >= named
        && library.packages <= named.saturating_add(unnamed)
        && library.statements >= most
        && (packages.truncated() || u128::from(library.statements) <= together);
    if !holds {
        return Err(refuse(
            "imports.external.standard_library",
            "`packages`, as many as the list marks or more, and no more than those and the packages that it does not name; and `statements`, no more than `imports.external.statements`, no fewer than name any marked package, no more than name the marked packages together where the list names every package, and `0` exactly where `packages` is",
        ));
    }
    if (imports.missing.statements == 0) != (imports.missing.names == 0) {
        return Err(refuse(
            "imports.missing",
            "statements that write a missing import exactly where there is a missing import",
        ));
    }
    Ok(())
}
