// SPDX-License-Identifier: MIT OR Apache-2.0
//! What holds across the lists of one part of a profile, once each is read: the list by project against the other lists of the roots (2.9 of `docs/spec/profile.md`), and the counts of the imports against each other (2.10).

use super::parts::{Imports, RootSource, Roots, UsedRoot};
use super::projects::Project;
use super::read::{ProfileError, refuse};

/// The list by project, by its path in a profile.
const BY_PROJECT: &str = "roots.by_project";

/// Returns whether each item of the flat lists of `roots` that names the `file` of `project` is held by that project's own lists, where they are not truncated: a root of `roots.used` stated by that file, a root dropped as it is written, and a project passed over with the same `why`.
fn holds(roots: &Roots, project: &Project) -> bool {
    let Some(own) = &project.file else {
        return true;
    };
    let stated =
        |root: &&UsedRoot| matches!(&root.source, RootSource::Stated { file } if file == own);
    let given = roots.used.items().iter().filter(stated).all(|root| {
        project.used.truncated()
            || project
                .used
                .items()
                .iter()
                .any(|gives| gives.folder == root.folder)
    });
    let dropped = roots
        .dropped
        .items()
        .iter()
        .filter(|dropped| dropped.file == *own)
        .all(|dropped| project.dropped.truncated() || project.dropped.items().contains(dropped));
    let passed = roots
        .passed_over
        .items()
        .iter()
        .filter(|passed| passed.file == *own)
        .all(|passed| project.why.as_ref() == Some(&passed.why));
    given && dropped && passed
}

/// Returns whether a root of `roots.used` that `roots` names is given.
fn given(roots: &Roots) -> bool {
    roots
        .used
        .items()
        .iter()
        .any(|root| root.source == RootSource::Given)
}

/// Returns whether the totals of `roots` are those that its projects add up to: where the list by project names every project, as many roots dropped and as many projects passed over, and, where no root is given, no more roots than the projects give together; where it is truncated, no fewer of each of the first two than the projects named count.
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
    let gave: u128 = projects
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
            && (given(roots) || u128::from(roots.used.total()) <= gave)
    }
}

/// Returns whether the roots of `roots.used` are the ones that the projects give, where no list concerned is truncated: each root that is not given is given by a project, with the source that the first project in the list's order that gives its folder gives it with, and each root of a project is a folder of `roots.used`.
fn first_found(roots: &Roots) -> bool {
    let projects = roots.by_project.items();
    let whole = !roots.by_project.truncated()
        && !roots.used.truncated()
        && projects.iter().all(|project| !project.used.truncated());
    if !whole {
        return true;
    }
    let first = |folder: &str| {
        projects
            .iter()
            .flat_map(|project| project.used.items())
            .find(|gives| gives.folder == folder)
    };
    let sourced = roots
        .used
        .items()
        .iter()
        .filter(|root| root.source != RootSource::Given)
        .all(|root| first(&root.folder).is_some_and(|gives| gives.source == root.source));
    let named = projects
        .iter()
        .flat_map(|project| project.used.items())
        .all(|gives| {
            roots
                .used
                .items()
                .iter()
                .any(|root| root.folder == gives.folder)
        });
    sourced && named
}

/// Returns `Ok` where the list by project of `roots` contradicts none of its other lists, as far as a profile alone shows it (2.9 of `docs/spec/profile.md`).
///
/// # Errors
///
/// The refusal of the first of these that does not hold: no project, no
/// root dropped and no project passed over beside a root that is given;
/// each item of a flat list that names the file of a project named, held
/// by that project's own lists; the totals that the projects add up to;
/// and, where no list concerned is truncated, the roots of `roots.used`
/// with the source of the first project that gives each.
pub(super) fn roots(roots: &Roots) -> Result<(), ProfileError> {
    let beside =
        roots.by_project.total() > 0 || roots.dropped.total() > 0 || roots.passed_over.total() > 0;
    if given(roots) && beside {
        return Err(refuse(
            "roots",
            "no project, no root dropped and no project passed over beside a root that is `given`",
        ));
    }
    if !roots
        .by_project
        .items()
        .iter()
        .all(|project| holds(roots, project))
    {
        return Err(refuse(
            BY_PROJECT,
            "projects whose own lists hold each root of `roots.used`, each root dropped and each project passed over that names their `file`",
        ));
    }
    if !adds_up(roots) {
        return Err(refuse(
            BY_PROJECT,
            "projects that drop together as many roots as `roots.dropped` counts, of which as many carry `why` as `roots.passed_over` counts, and that give together as many roots as `roots.used` counts or more",
        ));
    }
    if !first_found(roots) {
        return Err(refuse(
            BY_PROJECT,
            "projects that give each root of `roots.used` and no other, each root there with the source that the first project that gives it gives it with",
        ));
    }
    Ok(())
}

/// Returns `Ok` where the counts of `imports` hold together (2.10 of `docs/spec/profile.md`).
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
