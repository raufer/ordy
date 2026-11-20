// SPDX-License-Identifier: MIT OR Apache-2.0
//! `MAP-007` for a layer that hosts alone depend on, and its one exception:
//! the tests of the places that the depended crate's own section names.

use crate::map::broken::{Broken, Verdict, moved, verb};
use crate::map::place::{Place, Placed};
use crate::map::table::{Table, Within};
use crate::map::workspace::{Dependency, Section};
use crate::stages::joined;

/// The id of a dependency on a layer that hosts alone depend on.
pub const LINT: &str = "MAP-007";

/// Returns what `MAP-007` says of a dependency on a layer that hosts alone
/// depend on: silent when any place may depend on the layer or the crate is a
/// host, and holding for the exception in tests.
#[must_use]
pub fn hosts_alone(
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
        .own(&to.spelled(table))
        .map_or_else(Vec::new, |own| own.tests_of.clone());
    let excepted = dependency.section == Section::Tests && reaches(from, &tests_of);
    if excepted {
        return match from.member.examples_and_benches.first() {
            None => Verdict::Holds,
            Some(target) => Verdict::Breaks(Broken {
                lint: LINT,
                message: format!(
                    "`{a}` depends in its tests on `{b}`, and Cargo gives its {target} that dependency too, while only tests may reach `{b}`."
                ),
                fix: moved(target, b),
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
        lint: LINT,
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

#[cfg(test)]
mod tests {
    use super::{of, reaches};
    use crate::map::place::{Place, Placed};
    use crate::map::read::read;
    use crate::map::table::Within;
    use crate::map::workspace::Member;

    fn member(word: &str) -> Member {
        Member {
            name: format!("importa-{word}"),
            word: word.to_owned(),
            folder: String::new(),
            manifest: String::new(),
            dependencies: Vec::new(),
            examples_and_benches: Vec::new(),
        }
    }

    fn within(head: &str, layer: Option<&str>, word: Option<&str>) -> Within {
        Within {
            head: head.to_owned(),
            layer: layer.map(str::to_owned),
            word: word.map(str::to_owned),
        }
    }

    /// An exception reaches a crate by its row, its context, its context's layer, or its own word.
    ///
    /// Scenario: `run` and `compat`, both in the application of the engine, the face `cli`, a crate of the session's domain and the tool `replay` are each asked whether an exception names them, for an exception that names the row `faces`, that row with a layer, the context `engine`, the layer `engine.application`, the crate `engine.application.run`, and the layer `engine.domain`.
    ///
    /// Expected behavior:
    /// - the row names `cli` alone, and with a layer beside it names nothing;
    /// - the context and the layer each name `run` and `compat`, and neither the face nor the session's crate;
    /// - the crate names `run` and not `compat`;
    /// - a layer of another name names neither, and nothing names a tool.
    #[test]
    fn an_exception_reaches_a_row_a_context_a_layer_or_one_crate() {
        let layer = |context: &str, layer: &str| Place::Layer {
            context: context.to_owned(),
            layer: layer.to_owned(),
        };
        let (run, compat, cli, session, replay) = (
            member("run"),
            member("compat"),
            member("cli"),
            member("session"),
            member("replay"),
        );
        let placed = [
            Placed {
                member: &run,
                place: layer("engine", "application"),
            },
            Placed {
                member: &compat,
                place: layer("engine", "application"),
            },
            Placed {
                member: &cli,
                place: Place::Row("faces".to_owned()),
            },
            Placed {
                member: &session,
                place: layer("session", "domain"),
            },
            Placed {
                member: &replay,
                place: Place::Tool("replay".to_owned()),
            },
        ];
        let named = |exception: Within| -> Vec<&str> {
            placed
                .iter()
                .filter(|from| reaches(from, std::slice::from_ref(&exception)))
                .map(|from| from.member.word.as_str())
                .collect()
        };

        assert_eq!(named(within("faces", None, None)), ["cli"]);
        assert_eq!(
            named(within("faces", Some("application"), None)),
            Vec::<&str>::new()
        );
        assert_eq!(named(within("engine", None, None)), ["run", "compat"]);
        assert_eq!(
            named(within("engine", Some("application"), None)),
            ["run", "compat"]
        );
        assert_eq!(
            named(within("engine", Some("application"), Some("run"))),
            ["run"]
        );
        assert_eq!(
            named(within("engine", Some("domain"), None)),
            Vec::<&str>::new()
        );
        assert_eq!(named(within("replay", None, None)), Vec::<&str>::new());
    }

    /// A message names whose tests an exception means, for each form of place.
    ///
    /// Scenario: by the tree's own map, an exception for one crate, for a context's layer, for a row and for a context is each put in words.
    ///
    /// Expected behavior:
    /// - each reads as "of the crate" or "of a crate of", with the place in backticks.
    #[test]
    fn a_message_names_whose_tests_an_exception_means() {
        let table =
            read(include_str!("../../../../crates/map.toml")).expect("the tree's map reads");

        assert_eq!(
            of(&table, &within("engine", Some("application"), Some("run"))),
            "of the crate `run` of context `engine`"
        );
        assert_eq!(
            of(&table, &within("engine", Some("application"), None)),
            "of a crate of layer `application` of context `engine`"
        );
        assert_eq!(
            of(&table, &within("faces", None, None)),
            "of a crate of row `faces`"
        );
        assert_eq!(
            of(&table, &within("session", None, None)),
            "of a crate of context `session`"
        );
    }
}
