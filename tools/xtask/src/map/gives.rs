// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the map gives a crate to depend on: its row's list, its layer's, the
//! map of contexts, the crates its own section names, and in its tests the
//! suites of its context. And what `MAP-001` says of a dependency that none
//! of them gives, with the list that refused it.

use crate::map::broken::{Broken, verb};
use crate::map::place::{Place, Placed};
use crate::map::table::{Table, words};
use crate::map::workspace::{Dependency, Section};
use crate::stages::quoted;

/// The id of a dependency that the row, the layer or the crate's own section
/// does not give.
pub const LINT: &str = "MAP-001";

/// Returns whether the map gives `from` the dependency on `to`, with the
/// additions in tests.
#[must_use]
pub fn allowed(table: &Table, from: &Placed<'_>, to: &Placed<'_>, section: Section) -> bool {
    if also(table, from).contains(&to.spelled(table)) {
        return true;
    }
    match (&from.place, &to.place) {
        (Place::Row(row), _) => to.place.row(table).is_some_and(|target| {
            table
                .row(row)
                .is_some_and(|(_, found)| found.may_depend_on.iter().any(|name| name == target))
        }),
        (Place::Layer { layer, .. }, Place::Row(row)) => table
            .layer(layer)
            .is_some_and(|(_, found)| found.may_depend_on.contains(row)),
        (
            Place::Layer { context, layer },
            Place::Layer {
                context: other,
                layer: theirs,
            },
        ) => {
            let by_layer = table
                .layer(layer)
                .is_some_and(|(_, found)| found.may_depend_on.contains(theirs));
            if context == other {
                by_layer || for_tests(table, from, to, section)
            } else {
                by_context(table, context, other, theirs) && (by_layer || layer == theirs)
            }
        }
        (Place::Layer { .. }, Place::Tool(_)) | (Place::Tool(_), _) => false,
    }
}

/// The crates that a crate's own section lets it depend on, beyond its layer,
/// each by its place.
fn also(table: &Table, from: &Placed<'_>) -> Vec<String> {
    table
        .own(&from.spelled(table))
        .map_or_else(Vec::new, |own| own.may_also_depend_on.clone())
}

/// Whether a context may depend on a layer of `other`: always its own.
fn by_context(table: &Table, context: &str, other: &str, layer: &str) -> bool {
    context == other
        || table.contexts.iter().any(|known| {
            known.name == context
                && known
                    .may_depend_on
                    .iter()
                    .any(|(that, theirs)| that == other && theirs == layer)
        })
}

/// Whether `to` is a suite of `from`'s context that `from` reaches: in its
/// tests, or as the suite's own port.
fn for_tests(table: &Table, from: &Placed<'_>, to: &Placed<'_>, section: Section) -> bool {
    let (
        Place::Layer { context, layer },
        Place::Layer {
            context: other,
            layer: theirs,
        },
    ) = (&from.place, &to.place)
    else {
        return false;
    };
    let (a, b) = (&from.member.word, &to.member.word);
    context == other
        && ((section == Section::Tests && test_crate(table, to))
            || (layer == theirs
                && table.layer(theirs).is_some_and(|(_, found)| {
                    found
                        .test_suffixes
                        .iter()
                        .any(|suffix| *a == format!("{b}{suffix}"))
                })))
}

/// Returns whether a crate is a suite: in a layer with `test_suffixes`, and
/// named with one of them.
#[must_use]
pub fn test_crate(table: &Table, placed: &Placed<'_>) -> bool {
    let Place::Layer { layer, .. } = &placed.place else {
        return false;
    };
    table.layer(layer).is_some_and(|(_, found)| {
        found
            .test_suffixes
            .iter()
            .any(|suffix| placed.member.word.ends_with(suffix.as_str()))
    })
}

/// Returns what `MAP-001` says of a dependency of `from` on `to` that the map
/// does not give, with the list that refused it.
#[must_use]
pub fn refused(
    table: &Table,
    from: &Placed<'_>,
    to: &Placed<'_>,
    dependency: &Dependency,
) -> Broken {
    let (a, b) = (&from.member.word, &to.member.word);
    let own = also(table, from);
    let reason = match (&from.place, &to.place) {
        (
            Place::Layer { context, .. },
            Place::Layer {
                context: other,
                layer,
            },
        ) if !by_context(table, context, other, layer) => of_contexts(table, context),
        (
            Place::Layer { context, layer },
            Place::Layer {
                context: other,
                layer: theirs,
            },
        ) if context == other && layer == theirs => format!(
            "a crate depends on a crate of its own layer only where its `may_also_depend_on` in `crates/map.toml` names that crate, and that of `{a}` names {}",
            quoted(&words(&own))
        ),
        (Place::Layer { layer, .. }, _) => {
            let list = table
                .layer(layer)
                .map_or_else(Vec::new, |(_, found)| found.may_depend_on.clone());
            let layers = if list.is_empty() {
                format!("layer `{layer}` may depend on no other layer and on no row")
            } else {
                format!("layer `{layer}` may depend only on {}", quoted(&list))
            };
            if own.is_empty() {
                layers
            } else {
                format!(
                    "{layers}; `{a}` may also depend on {}",
                    quoted(&words(&own))
                )
            }
        }
        (Place::Row(row) | Place::Tool(row), _) => {
            let list = table
                .row(row)
                .map_or_else(Vec::new, |(_, found)| found.may_depend_on.clone());
            format!(
                "{} may depend only on {}",
                from.place.shown(),
                quoted(&list)
            )
        }
    };
    Broken {
        lint: LINT,
        message: format!(
            "`{a}`, in {}, {} `{b}`, in {}, and {reason}.",
            from.place.shown(),
            verb(dependency.section),
            to.place.shown()
        ),
        fix: format!(
            "Remove the dependency, or move what `{a}` needs into a crate that it may depend on. `crates/map.toml` says what each row, context and layer may depend on."
        ),
    }
}

/// What the map of contexts gives `context` of another context.
fn of_contexts(table: &Table, context: &str) -> String {
    let reach: Vec<String> = table
        .contexts
        .iter()
        .find(|known| known.name == context)
        .map_or_else(Vec::new, |known| {
            known
                .may_depend_on
                .iter()
                .map(|(that, theirs)| format!("{that}.{theirs}"))
                .collect()
        });
    if reach.is_empty() {
        format!("context `{context}` depends on nothing of another context")
    } else {
        format!(
            "of another context, context `{context}` may depend only on {}",
            quoted(&reach)
        )
    }
}
