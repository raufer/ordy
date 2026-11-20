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
//!    depend on.
//! 4. `MAP-007`: a crate outside a host depends on a layer that hosts alone
//!    depend on, save the one exception in tests.
//! 5. `MAP-003`: a crate depends on a layer of a context that its row does
//!    not reach.
//! 6. `MAP-012`: a crate depends on a suite outside its tests, where the same
//!    dependency would pass in its tests.
//! 7. `MAP-001`: a crate depends on what its row, its layer and its own
//!    section do not give it.
//!
//! A dependency for tests is judged as a normal one, with three additions: a
//! context's suites, the exception of `MAP-007`, and a tool that tests may
//! depend on. A dependency of the build script is judged as a normal one. A
//! suite is a crate of a layer with `test_suffixes`, named with one of them.

use crate::map::broken::{Broken, verb};
use crate::map::gives::{allowed, refused, test_crate};
use crate::map::place::{self, Place, Placed};
use crate::map::table::{DependedOn, Table, Within, joined};
use crate::map::workspace::{Dependency, Section};
use crate::stages::quoted;

/// The id of a dependency on a layer of a context that the row does not reach.
pub const PAST: &str = "MAP-003";
/// The id of a dependency on the workspace of a crate that has none there.
pub const ALONE: &str = "MAP-004";
/// The id of a dependency on the workspace of a crate whose row has none there.
pub const ROW_ALONE: &str = "MAP-005";
/// The id of a dependency on a layer that hosts alone depend on.
pub const HOSTS_ALONE: &str = "MAP-007";
/// The id of a dependency on a suite outside a crate's tests.
pub const TESTS_ALONE: &str = "MAP-012";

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
    let to = dependency
        .folder
        .as_ref()
        .and_then(|folder| placed.iter().find(|other| &other.member.folder == folder))?;
    let (a, b) = (&from.member.word, &to.member.word);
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
    if let Some(broken) = past(table, from, to, verb) {
        return Some(broken);
    }
    if dependency.section != Section::Tests
        && test_crate(table, to)
        && allowed(table, from, to, Section::Tests)
    {
        return Some(Broken {
            lint: TESTS_ALONE,
            message: format!(
                "`{a}` {verb} `{b}`, a suite by its name, and a suite is only ever a test's dependency."
            ),
            fix: format!(
                "Move `{}` from `[{}]` to `[dev-dependencies]`.",
                dependency.key,
                dependency.section.table()
            ),
        });
    }
    (!allowed(table, from, to, dependency.section)).then(|| refused(table, from, to, dependency))
}

/// Names what one lint says of a dependency.
enum Verdict {
    /// The lint does not speak of it.
    Silent,
    /// The lint allows it, and no later lint is asked.
    Holds,
    /// The lint refuses it.
    Breaks(Broken),
}

/// `MAP-004` for a crate whose own section gives it nothing of the workspace,
/// and `MAP-005` for a crate of a row that is given none.
fn alone(table: &Table, from: &Placed<'_>, to: &Placed<'_>, verb: &str) -> Option<Broken> {
    let (a, b) = (&from.member.word, &to.member.word);
    let fix = format!("Remove the dependency, and write what `{a}` needs from `{b}` inside `{a}`.");
    if table.own(a).is_some_and(|own| own.alone) {
        return Some(Broken {
            lint: ALONE,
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
        lint: ROW_ALONE,
        message: format!(
            "`{a}`, in row `{row}`, {verb} `{b}`, a crate of the workspace, and a crate of row `{row}` depends on no crate of the workspace, in its tests either."
        ),
        fix,
    })
}

/// `MAP-002` for a dependency on a tool, or a tool's dependency.
fn tools(table: &Table, from: &Placed<'_>, to: &Placed<'_>, dependency: &Dependency) -> Verdict {
    let (a, b) = (&from.member.word, &to.member.word);
    let verb = verb(dependency.section);
    if let Place::Tool(tool) = &to.place {
        let in_tests = table
            .tool(tool)
            .is_some_and(|known| known.depended_on == DependedOn::InTestsAlone);
        if !in_tests {
            return Verdict::Breaks(Broken {
                lint: place::LINT,
                message: format!(
                    "`{a}` {verb} `{b}`, the tool in `{}`, and nothing depends on that tool.",
                    to.member.folder
                ),
                fix: format!(
                    "Remove the dependency, and move what both need into a crate that `{a}` may depend on."
                ),
            });
        }
        if dependency.section != Section::Tests {
            return Verdict::Breaks(Broken {
                lint: place::LINT,
                message: format!(
                    "`{a}` {verb} `{b}`, the tool in `{}`, and a crate depends on that tool in its tests alone.",
                    to.member.folder
                ),
                fix: format!(
                    "Move `{}` from `[{}]` to `[dev-dependencies]`, or remove it.",
                    dependency.key,
                    dependency.section.table()
                ),
            });
        }
        if !matches!(from.place, Place::Tool(_)) {
            return Verdict::Holds;
        }
    }
    let Place::Tool(tool) = &from.place else {
        return Verdict::Silent;
    };
    let may_depend_on = table
        .tool(tool)
        .map_or_else(Vec::new, |known| known.may_depend_on.clone());
    if may_depend_on.contains(b) {
        return Verdict::Holds;
    }
    let may = if may_depend_on.is_empty() {
        "depends on no crate of the workspace".to_owned()
    } else {
        format!("may depend only on {}", quoted(&may_depend_on))
    };
    Verdict::Breaks(Broken {
        lint: place::LINT,
        message: format!("The tool `{a}` {verb} `{b}`, and the tool `{a}` {may}."),
        fix: format!(
            "Remove the dependency: `[tool.{tool}]` in `crates/map.toml` lists what `{a}` may depend on."
        ),
    })
}

/// `MAP-007` for a dependency on a layer that hosts alone depend on: silent
/// when any place may depend on the layer or the crate is a host, and holding
/// for the exception in tests.
fn hosts_alone(
    table: &Table,
    from: &Placed<'_>,
    to: &Placed<'_>,
    dependency: &Dependency,
) -> Verdict {
    let Place::Layer { layer, .. } = &to.place else {
        return Verdict::Silent;
    };
    let Some((_, found)) = table.layer(layer) else {
        return Verdict::Silent;
    };
    let only = &found.depended_on_only_by;
    if only.is_empty()
        || from
            .place
            .row(table)
            .is_some_and(|row| only.iter().any(|host| host == row))
    {
        return Verdict::Silent;
    }
    let (a, b) = (&from.member.word, &to.member.word);
    let tests_of = table
        .own(b)
        .map_or_else(Vec::new, |own| own.tests_of.clone());
    let excepted = dependency.section == Section::Tests && reaches(from, &tests_of);
    if excepted {
        return match from.member.examples_and_benches.first() {
            None => Verdict::Holds,
            Some(target) => Verdict::Breaks(Broken {
                lint: HOSTS_ALONE,
                message: format!(
                    "`{a}` depends in its tests on `{b}`, and Cargo gives its {target} that dependency too, while only tests may reach `{b}`."
                ),
                fix: format!(
                    "Move the {target} to a crate whose tests do not depend on `{b}`, or remove it."
                ),
            }),
        };
    }
    let rows: Vec<String> = only.iter().map(|row| format!("row `{row}`")).collect();
    let places: Vec<String> = tests_of.iter().map(|within| of(table, within)).collect();
    let exception = if places.is_empty() {
        String::new()
    } else {
        format!(" The tests {} alone may depend on `{b}`.", joined(&places))
    };
    Verdict::Breaks(Broken {
        lint: HOSTS_ALONE,
        message: format!(
            "`{a}`, in {}, {} `{b}`, in {}, and only {} may depend on layer `{layer}`.{exception}",
            from.place.shown(),
            verb(dependency.section),
            to.place.shown(),
            joined(&rows)
        ),
        fix: format!("Depend on the port that `{b}` implements, and let a host pass `{b}` in."),
    })
}

/// A place of an exception as a message names whose tests it means, such as
/// ``of a crate of row `faces` ``.
fn of(table: &Table, within: &Within) -> String {
    let head = &within.head;
    match (&within.layer, &within.word) {
        (Some(_), Some(word)) => format!("of the crate `{word}` of context `{head}`"),
        (Some(layer), None) => format!("of a crate of layer `{layer}` of context `{head}`"),
        (None, _) if table.row(head).is_some() => format!("of a crate of row `{head}`"),
        (None, _) => format!("of a crate of context `{head}`"),
    }
}

/// Whether a member's place is one of `tests_of`: its row, its context, its
/// context's layer, or the crate itself.
fn reaches(from: &Placed<'_>, tests_of: &[Within]) -> bool {
    tests_of.iter().any(|within| match &from.place {
        Place::Row(row) => within.layer.is_none() && &within.head == row,
        Place::Layer { context, layer } => {
            &within.head == context
                && within
                    .layer
                    .as_ref()
                    .is_none_or(|narrower| narrower == layer)
                && within
                    .word
                    .as_ref()
                    .is_none_or(|word| word == &from.member.word)
        }
        Place::Tool(_) => false,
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
        lint: PAST,
        message: format!(
            "`{a}`, in row `{row}`, {verb} `{b}`, in {}, and of a context a crate of row `{row}` depends only on a crate of layer {reached}.",
            to.place.shown()
        ),
        fix: format!(
            "Remove the dependency, and reach what `{a}` needs of `{b}` through a crate of layer {reached}."
        ),
    })
}
