// SPDX-License-Identifier: MIT OR Apache-2.0
//! `MAP-002` for the members outside the rows: nothing depends on a tool,
//! save a crate in its tests on a tool that states so, and a tool depends
//! only on the crates that the map lists for it.

use crate::map::broken::{Broken, Verdict, moved, verb};
use crate::map::place::{self, Place, Placed};
use crate::map::table::{DependedOn, Table};
use crate::map::workspace::{Dependency, Section};
use crate::stages::quoted;

/// Returns what `MAP-002` says of a dependency on a tool, or of a tool's
/// dependency; silent when neither crate is a tool.
#[must_use]
pub fn tools(
    table: &Table,
    from: &Placed<'_>,
    to: &Placed<'_>,
    dependency: &Dependency,
) -> Verdict {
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
            return match from.member.examples_and_benches.first() {
                None => Verdict::Holds,
                Some(target) => Verdict::Breaks(Broken {
                    lint: place::LINT,
                    message: format!(
                        "`{a}` depends in its tests on `{b}`, the tool in `{}`, and Cargo gives its {target} that dependency too, while a crate depends on that tool in its tests alone.",
                        to.member.folder
                    ),
                    fix: moved(target, b),
                }),
            };
        }
    }
    let Place::Tool(tool) = &from.place else {
        return Verdict::Silent;
    };
    let may_depend_on = table
        .tool(tool)
        .map_or_else(Vec::new, |known| known.may_depend_on.clone());
    if may_depend_on.contains(&to.spelled(table)) {
        return Verdict::Holds;
    }
    // By its place, since a crate of the same word may sit elsewhere.
    let may = if may_depend_on.is_empty() {
        "depends on no crate of the workspace".to_owned()
    } else {
        format!("may depend only on {}", quoted(&may_depend_on))
    };
    Verdict::Breaks(Broken {
        lint: place::LINT,
        message: format!(
            "The tool `{a}` {verb} `{b}`, in {}, and the tool `{a}` {may}.",
            to.place.shown()
        ),
        fix: format!(
            "Remove the dependency: `[tool.{tool}]` in `crates/map.toml` lists what `{a}` may depend on."
        ),
    })
}
