// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads `crates/map.toml`, the map of what each row, context and layer may
//! depend on, and refuses a map that the lint cannot judge by.
//!
//! A map with a fault is a finding of its own, `[map]`, at the faulty line,
//! and no crate is judged by it. Every key the map may hold is read, and an
//! unknown one is a fault, so that a mistyped key never passes as no key.

use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::reader::Reader;
use crate::map::table::{Lines, Table, fault};
use crate::map::whole;

/// Reads the map from its text.
///
/// # Errors
///
/// Returns one `[map]` finding for each fault, at its line.
pub fn read(text: &str) -> Result<Table, Vec<Finding>> {
    let document = DeTable::parse(text).map_err(|error| {
        let at = error.span().map_or(0, |span| span.start);
        vec![fault(
            text,
            at,
            &format!(
                "The file is not TOML that can be read: {}",
                error.message().trim()
            ),
            "Correct the TOML at this line.",
        )]
    })?;
    let mut reader = Reader {
        text,
        faults: Vec::new(),
    };
    let (table, listed) = reader.table(document.get_ref());
    if !reader.faults.is_empty() {
        return Err(reader.faults);
    }
    let faults = whole::faults(&table, &listed, text, &lines(document.get_ref()));
    if faults.is_empty() {
        Ok(table)
    } else {
        Err(faults)
    }
}

/// The start of each section of the map, named `<section>.<name>`, and of
/// each top-level list, named as it is.
fn lines(document: &DeTable<'_>) -> Lines {
    let mut lines = Vec::new();
    for (section, value) in document {
        if let DeValue::Table(entries) = value.get_ref() {
            for name in entries.keys() {
                let named = format!("{}.{}", section.get_ref(), name.get_ref());
                lines.push((named, name.span().start));
            }
        } else {
            lines.push((section.get_ref().to_string(), section.span().start));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::read;
    use crate::map::table::{DependedOn, Holds};

    /// Each row, context and layer keeps the one sentence that a hub's map takes for it.
    ///
    /// Scenario: the tree's own map is read.
    ///
    /// Expected behavior:
    /// - the row `hosts`, the context `session` and the layer `ports` each give their `says` line as the map states it;
    /// - no row, context or layer has an empty one.
    #[test]
    fn each_row_context_and_layer_keeps_its_says_line() {
        let table = read(include_str!("../../../../crates/map.toml")).unwrap_or_default();

        let row = table.row("hosts").map(|(_, row)| row.says.as_str());
        let context = table
            .contexts
            .iter()
            .find(|context| context.name == "session")
            .map(|context| context.says.as_str());
        let layer = table.layer("ports").map(|(_, layer)| layer.says.as_str());
        assert_eq!(
            row,
            Some("The programs: each composes, and holds no logic.")
        );
        assert_eq!(
            context,
            Some("The supporting context: it reads the engine, and never changes an answer.")
        );
        assert_eq!(
            layer,
            Some(
                "The traits that application calls and infrastructure implements, with an in-memory form of each."
            )
        );
        assert!(
            table.rows.iter().all(|row| !row.says.is_empty())
                && table
                    .contexts
                    .iter()
                    .all(|context| !context.says.is_empty())
                && table.layers.iter().all(|layer| !layer.says.is_empty())
        );
    }

    /// The tree's own map.
    const MAP: &str = include_str!("../../../../crates/map.toml");

    /// The `[map]` findings of the tree's map with `old` replaced by `new`, as
    /// `line: message`.
    fn faults(old: &str, new: &str) -> Vec<String> {
        assert!(MAP.contains(old), "{old}");
        read(&MAP.replacen(old, new, 1)).map_or_else(
            |found| {
                found
                    .into_iter()
                    .map(|finding| format!("{}: {}", finding.line, finding.message))
                    .collect()
            },
            |_| Vec::new(),
        )
    }

    /// The tree's own map reads, and holds what the workspace's design states.
    ///
    /// Scenario: `crates/map.toml` as committed is read.
    ///
    /// Expected behavior:
    /// - it holds six rows, two contexts, four layers, eight crates with a section of their own and three tools;
    /// - the row `contexts` holds the contexts;
    /// - `facts` depends on nothing of the workspace, `rules` may also depend on `measures`, `graph` and `facts`, and `impact` on `graph` and `facts`;
    /// - a crate may depend on the tool `model` in its tests alone, and nothing depends on `xtask`.
    #[test]
    fn the_tree_s_map_reads_whole() {
        let table = read(MAP).expect("the tree's map reads");

        assert_eq!(table.rows.len(), 6);
        assert_eq!(table.contexts.len(), 2);
        assert_eq!(table.layers.len(), 4);
        assert_eq!(table.crates.len(), 8);
        assert_eq!(table.tools.len(), 3);
        assert_eq!(
            table
                .contexts_row()
                .map(|row| (row.name.as_str(), row.holds)),
            Some(("contexts", Holds::Contexts))
        );
        assert_eq!(table.own("facts").map(|own| own.alone), Some(true));
        assert_eq!(
            table
                .own("rules")
                .map(|own| own.may_also_depend_on.join(" ")),
            Some("measures graph facts".to_owned())
        );
        assert_eq!(
            table
                .own("impact")
                .map(|own| own.may_also_depend_on.join(" ")),
            Some("graph facts".to_owned())
        );
        assert_eq!(
            table.tool("model").map(|tool| tool.depended_on),
            Some(DependedOn::InTestsAlone)
        );
        assert_eq!(
            table.tool("xtask").map(|tool| tool.depended_on),
            Some(DependedOn::Never)
        );
    }

    /// Text that is not TOML is one fault, at the line that stops the reader.
    ///
    /// Scenario: the header `[row.formats]`, on line 37 of the map, loses its closing bracket.
    ///
    /// Expected behavior:
    /// - one `[map]` finding, on line 37, that says the file is not TOML that can be read.
    #[test]
    fn text_that_is_not_toml_is_one_fault_at_its_line() {
        let found = faults("[row.formats]", "[row.formats");

        assert_eq!(found.len(), 1);
        assert!(
            found[0].starts_with("37: The file is not TOML that can be read:"),
            "{found:?}"
        );
    }

    /// Each fault of a map that reads is one finding, at the line of its key or its section.
    ///
    /// Scenario: the tree's map is read ten times, each with one planted fault: an unknown key, a `holds` of no kind, a layer that may depend on a row above the contexts, a row that may depend on a row above it, a section that no list names, a context that names its own layer, an exception that names no place, `of_a_context` that names no layer, a `depends_on` with another value, and a `depended_on` with another value.
    ///
    /// Expected behavior:
    /// - each reading gives exactly one finding, with the line and the message that the fault earns.
    #[test]
    fn each_fault_of_a_map_that_reads_is_one_finding_at_its_section() {
        let cases = [
            (
                "holds = \"itself\"",
                "holds = \"itself\"\nhold = 1",
                "40: `formats` has no key `hold`.",
            ),
            (
                "holds = \"itself\"",
                "holds = \"one\"",
                "39: `holds` is not one of `crates`, `itself` and `contexts`.",
            ),
            (
                "may_depend_on = [\"ports\", \"domain\", \"utils\"]",
                "may_depend_on = [\"ports\", \"domain\", \"utils\", \"hosts\"]",
                "71: `infrastructure` may depend on `hosts`, which is neither a layer below it nor a row that the contexts may depend on.",
            ),
            (
                "may_depend_on = []\n\n[row.mechanisms]",
                "may_depend_on = [\"faces\"]\n\n[row.mechanisms]",
                "37: `formats` may depend on `faces`, a row above it, and dependencies run downward.",
            ),
            (
                "[context.engine]",
                "[row.extra]\nsays = \"x\"\nholds = \"crates\"\nmay_depend_on = []\n\n[context.engine]",
                "55: `[row.extra]` is not named in `rows`.",
            ),
            (
                "[\"engine.ports\", \"engine.domain\"]",
                "[\"engine.ports\", \"session.domain\"]",
                "59: `session` may depend on `session.domain`, which is no layer of another context.",
            ),
            (
                "[\"engine.application.run\", \"faces\"]",
                "[\"engine.application.run\", \"facse\"]",
                "115: `tests_of` of `parse-ruff` names `facse`, which is no row, no context and no layer or crate of one.",
            ),
            (
                "of_a_context = [\"application\"]",
                "of_a_context = [\"aplication\"]",
                "26: `of_a_context` of `faces` names `aplication`, which is no layer.",
            ),
            (
                "depends_on = \"nothing of the workspace\"",
                "depends_on = \"nothing\"",
                "98: `depends_on` is not `nothing of the workspace`.",
            ),
            (
                "may_depend_on = []\ndepended_on = \"in tests alone\"",
                "may_depend_on = []\ndepended_on = \"in tests\"",
                "134: `depended_on` is not `in tests alone`.",
            ),
        ];
        for (old, new, expected) in cases {
            assert_eq!(faults(old, new), [expected]);
        }
    }

    /// A missing list is one fault, and stops the faults of the map read whole.
    ///
    /// Scenario: the list `contexts` is taken out of the tree's map.
    ///
    /// Expected behavior:
    /// - one `[map]` finding on line 1, that the map has no list `contexts`;
    /// - no finding for the two context sections that the missing list no longer names.
    #[test]
    fn a_missing_list_is_one_fault_and_no_other_is_reported() {
        assert_eq!(
            faults("contexts = [\"engine\", \"session\"]\n", ""),
            ["1: The map has no list `contexts`."]
        );
    }
}
