// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges each dependency that a member declares on another member against
//! the map, and gives the one lint that it breaks, the most particular:
//!
//! 1. `MAP-004`: a crate that depends on nothing of the workspace depends on
//!    a member.
//! 2. `MAP-005`: a crate of a row that depends on nothing of the workspace
//!    depends on a member.
//! 3. `MAP-002`: a tool depends on what the map does not list for it, or a
//!    crate depends on a tool, save in its tests on a tool that tests may
//!    depend on ([`crate::map::tools`]).
//! 4. `MAP-007`: a crate outside a host depends on a layer that hosts alone
//!    depend on, save the one exception in tests ([`crate::map::hosts`]).
//! 5. `MAP-003`: a crate depends on a layer of a context that its row does
//!    not reach; or, from such a row, on a crate that names the crates that
//!    alone may depend on it, and is not one of them.
//! 6. `MAP-001`: any other crate depends on a crate that names the crates
//!    that alone may depend on it, and is not one of them.
//! 7. `MAP-012`: a crate depends on a suite outside its tests, where the same
//!    dependency would pass in its tests; or in its tests, while it has an
//!    example or a bench, which Cargo gives the tests' dependencies too.
//! 8. `MAP-001`: a crate depends on what its row, its layer and its own
//!    section do not give it.
//!
//! A dependency for tests is judged as a normal one, with three additions: a
//! context's suites, the exception of `MAP-007`, and a tool that tests may
//! depend on. A dependency of the build script is judged as a normal one. A
//! suite is a crate of a layer with `test_suffixes`, named with one of them.
//!
//! A crate's own section of the map is found by the crate's place, never by
//! its word alone, and so is each crate that a section names.

use crate::map::broken::{Broken, Verdict, moved, verb};
use crate::map::gives::{self, allowed, refused, test_crate};
use crate::map::hosts::hosts_alone;
use crate::map::place::{Place, Placed};
use crate::map::table::Table;
use crate::map::tools::tools;
use crate::map::workspace::{Dependency, Section};
use crate::stages::quoted;

/// The id of a dependency on a layer of a context that the row does not reach.
pub const PAST_LINT: &str = "MAP-003";
/// The id of a dependency on the workspace of a crate that has none there.
pub const ALONE_LINT: &str = "MAP-004";
/// The id of a dependency on the workspace of a crate whose row has none there.
pub const ROW_ALONE_LINT: &str = "MAP-005";
/// The id of a dependency on a suite outside a crate's tests.
pub const TESTS_ALONE_LINT: &str = "MAP-012";

/// Returns the lint that `dependency` of `from` breaks, if any. `placed`
/// holds every member that has a place; a dependency on a member with none
/// is left to that member's own finding, and a dependency on a crate outside
/// the workspace is not the map's.
#[must_use]
pub fn judge(
    table: &Table,
    placed: &[Placed<'_>],
    from: &Placed<'_>,
    dependency: &Dependency,
) -> Option<Broken> {
    let to = target(placed, from, dependency)?;
    let verb = verb(dependency.section);
    if let Some(broken) = alone(table, from, to, verb) {
        return Some(broken);
    }
    for verdict in [
        tools(table, from, to, dependency),
        hosts_alone(table, from, to, dependency),
    ] {
        match verdict {
            Verdict::Silent => {}
            Verdict::Holds => return None,
            Verdict::Breaks(broken) => return Some(broken),
        }
    }
    past(table, from, to, verb)
        .or_else(|| only_by(table, from, to, verb))
        .or_else(|| suite(table, from, to, dependency))
        .or_else(|| {
            (!allowed(table, from, to, dependency.section))
                .then(|| refused(table, from, to, dependency))
        })
}

/// The member that a dependency names: by its folder when its manifest gives
/// a path, and else by its name, so that a crate of the workspace declared by
/// a version is judged as the crate it is. By its name it is only ever a
/// crate under `crates/`, since a tool is never published, and never the
/// crate that declares it, whose own release is another crate.
fn target<'p, 'w>(
    placed: &'p [Placed<'w>],
    from: &Placed<'_>,
    dependency: &Dependency,
) -> Option<&'p Placed<'w>> {
    match &dependency.folder {
        Some(folder) => placed.iter().find(|other| &other.member.folder == folder),
        None => placed.iter().find(|other| {
            other.member.name == dependency.name
                && !matches!(other.place, Place::Tool(_))
                && other.member.folder != from.member.folder
        }),
    }
}

/// `MAP-004` for a crate whose own section gives it nothing of the workspace,
/// and `MAP-005` for a crate of a row that is given none.
fn alone(table: &Table, from: &Placed<'_>, to: &Placed<'_>, verb: &str) -> Option<Broken> {
    let (a, b) = (&from.member.word, &to.member.word);
    let fix = format!("Remove the dependency, and write what `{a}` needs from `{b}` inside `{a}`.");
    if table.own(&from.spelled(table)).is_some_and(|own| own.alone) {
        return Some(Broken {
            lint: ALONE_LINT,
            message: format!(
                "`{a}` {verb} `{b}`, a crate of the workspace, and `{a}` depends on no crate of the workspace, in its tests either."
            ),
            fix,
        });
    }
    let Place::Row(row) = &from.place else {
        return None;
    };
    let (_, found) = table.row(row)?;
    found.may_depend_on.is_empty().then(|| Broken {
        lint: ROW_ALONE_LINT,
        message: format!(
            "`{a}`, in row `{row}`, {verb} `{b}`, a crate of the workspace, and a crate of row `{row}` depends on no crate of the workspace, in its tests either."
        ),
        fix,
    })
}

/// `MAP-003` for a dependency on a layer of a context that the crate's row
/// does not reach.
fn past(table: &Table, from: &Placed<'_>, to: &Placed<'_>, verb: &str) -> Option<Broken> {
    let Place::Row(row) = &from.place else {
        return None;
    };
    let Place::Layer { layer, .. } = &to.place else {
        return None;
    };
    let (_, found) = table.row(row)?;
    if found.of_a_context.is_empty() || found.of_a_context.contains(layer) {
        return None;
    }
    let (a, b) = (&from.member.word, &to.member.word);
    let reached = quoted(&found.of_a_context);
    Some(Broken {
        lint: PAST_LINT,
        message: format!(
            "`{a}`, in row `{row}`, {verb} `{b}`, in {}, and of a context a crate of row `{row}` depends only on a crate of layer {reached}.",
            to.place.shown()
        ),
        fix: format!(
            "Remove the dependency, and reach what `{a}` needs of `{b}` through a crate of layer {reached}."
        ),
    })
}

/// `MAP-003` or `MAP-001` for a dependency on a crate that names the crates
/// that alone may depend on it: `MAP-003` from a row that reaches only some
/// layers of a context, since it reaches past the crate it was given, and
/// `MAP-001` from any other place.
fn only_by(table: &Table, from: &Placed<'_>, to: &Placed<'_>, verb: &str) -> Option<Broken> {
    let (a, b) = (&from.member.word, &to.member.word);
    let only = &table.own(&to.spelled(table))?.depended_on_only_by;
    if only.is_empty() || only.contains(&from.spelled(table)) {
        return None;
    }
    let narrowed = from
        .place
        .row(table)
        .and_then(|row| table.row(row))
        .is_some_and(|(_, found)| !found.of_a_context.is_empty());
    // By its place, since a crate of the same word may sit elsewhere.
    let named = quoted(only);
    Some(Broken {
        lint: if narrowed { PAST_LINT } else { gives::LINT },
        message: format!(
            "`{a}`, in {}, {verb} `{b}`, in {}, and only {named} may depend on `{b}`.",
            from.place.shown(),
            to.place.shown()
        ),
        fix: format!("Remove the dependency, and reach what `{a}` needs of `{b}` through {named}."),
    })
}

/// `MAP-012` for a dependency on a suite that would pass in the crate's
/// tests: outside them, or in them while the crate has an example or a bench.
fn suite(
    table: &Table,
    from: &Placed<'_>,
    to: &Placed<'_>,
    dependency: &Dependency,
) -> Option<Broken> {
    if !test_crate(table, to) || !allowed(table, from, to, Section::Tests) {
        return None;
    }
    let (a, b) = (&from.member.word, &to.member.word);
    if dependency.section != Section::Tests {
        return Some(Broken {
            lint: TESTS_ALONE_LINT,
            message: format!(
                "`{a}` {} `{b}`, a suite by its name, and a suite is only ever a test's dependency.",
                verb(dependency.section)
            ),
            fix: format!(
                "Move `{}` from `[{}]` to `[dev-dependencies]`.",
                dependency.key,
                dependency.section.table()
            ),
        });
    }
    let target = from.member.examples_and_benches.first()?;
    Some(Broken {
        lint: TESTS_ALONE_LINT,
        message: format!(
            "`{a}` depends in its tests on `{b}`, and Cargo gives its {target} that dependency too, while a suite is only ever a test's dependency."
        ),
        fix: moved(target, b),
    })
}
