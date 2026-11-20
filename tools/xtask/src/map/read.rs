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
    use crate::map::table::{DependedOn, Holds, Within};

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
    /// - it holds six rows, two contexts, four layers, nine crates with a section of their own and three tools;
    /// - the row `contexts` holds the contexts;
    /// - `facts` depends on nothing of the workspace, and each other crate of the domain may also depend on exactly the crates before it in the one order: `graph` on `facts`; `measures` and `impact` on `graph` and `facts`; `rules` on `measures`, `graph` and `facts`;
    /// - `run` may also depend on `compat`, `parse-ruff` on `fold` and `recordings-files` on `formats`, and `run` alone may depend on `compat`;
    /// - the tests of `run` and of the row `faces` alone may depend on `parse-ruff`, and the session on the engine's ports and domain alone;
    /// - a crate may depend on the tool `model` in its tests alone, and nothing depends on `xtask`.
    #[test]
    fn the_tree_s_map_reads_whole() {
        let table = read(MAP).expect("the tree's map reads");

        assert_eq!(table.rows.len(), 6);
        assert_eq!(table.contexts.len(), 2);
        assert_eq!(table.layers.len(), 4);
        assert_eq!(table.crates.len(), 9);
        assert_eq!(table.tools.len(), 3);
        assert_eq!(
            table
                .contexts_row()
                .map(|row| (row.name.as_str(), row.holds)),
            Some(("contexts", Holds::Contexts))
        );
        assert_eq!(table.own("facts").map(|own| own.alone), Some(true));
        let also = |word: &str| table.own(word).map(|own| own.may_also_depend_on.join(" "));
        assert_eq!(also("facts"), Some(String::new()));
        assert_eq!(also("graph"), Some("facts".to_owned()));
        assert_eq!(also("measures"), Some("graph facts".to_owned()));
        assert_eq!(also("rules"), Some("measures graph facts".to_owned()));
        assert_eq!(also("impact"), Some("graph facts".to_owned()));
        assert_eq!(also("run"), Some("compat".to_owned()));
        assert_eq!(also("parse-ruff"), Some("fold".to_owned()));
        assert_eq!(also("recordings-files"), Some("formats".to_owned()));
        assert_eq!(
            table
                .own("compat")
                .map(|own| own.depended_on_only_by.join(" ")),
            Some("run".to_owned())
        );
        assert_eq!(
            table.own("parse-ruff").map(|own| own
                .tests_of
                .iter()
                .map(Within::spelled)
                .collect::<Vec<_>>()
                .join(" ")),
            Some("engine.application.run faces".to_owned())
        );
        assert_eq!(
            table
                .contexts
                .iter()
                .map(|context| (context.name.as_str(), context.may_depend_on.len()))
                .collect::<Vec<_>>(),
            [("engine", 0), ("session", 2)]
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

    /// Each fault of one key or one section is one finding, at the line of that key or that section.
    ///
    /// Scenario: the tree's map is read once for each planted fault of a key or a section: an entry of no kind at the top, an unknown key, a `holds` of no kind, a missing `says`, a `says` that is no string, a missing `holds`, a missing `may_depend_on`, a list that is a string, a context's entry that names no layer, an exception with four parts and one with an empty part, a `depends_on` with another value, and a `depended_on` with another value.
    ///
    /// Expected behavior:
    /// - each reading gives exactly one finding, with the line and the message that the fault earns;
    /// - a fault of a value is on the value's line, and a missing key on the line of its section's name.
    #[test]
    fn each_fault_of_a_key_or_a_section_is_one_finding_at_its_line() {
        let cases = [
            (
                "rows = [",
                "extra = 1\nrows = [",
                "10: The map has no entry `extra`.",
            ),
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
                "says = \"The published language: one crate, and its folder is its row.\"\n",
                "",
                "37: `formats` has no `says`.",
            ),
            (
                "says = \"The published language: one crate, and its folder is its row.\"",
                "says = 1",
                "38: `says` is not a string.",
            ),
            ("holds = \"itself\"\n", "", "37: `formats` has no `holds`."),
            (
                "holds = \"itself\"\nmay_depend_on = []\n",
                "holds = \"itself\"\n",
                "37: `formats` has no `may_depend_on`.",
            ),
            (
                "may_depend_on = [\"formats\", \"mechanisms\", \"utils\"]",
                "may_depend_on = \"utils\"",
                "35: This value is not a list of strings.",
            ),
            (
                "[\"engine.ports\", \"engine.domain\"]",
                "[\"engine.ports\", \"domain\"]",
                "61: `domain` names no layer of a context.",
            ),
            (
                "[\"engine.application.run\", \"faces\"]",
                "[\"engine.application.run.tests\", \"faces\"]",
                "125: `engine.application.run.tests` names no row, context, layer or crate.",
            ),
            (
                "[\"engine.application.run\", \"faces\"]",
                "[\"engine..run\", \"faces\"]",
                "125: `engine..run` names no row, context, layer or crate.",
            ),
            (
                "depends_on = \"nothing of the workspace\"",
                "depends_on = \"nothing\"",
                "99: `depends_on` is not `nothing of the workspace`.",
            ),
            (
                "may_depend_on = []\ndepended_on = \"in tests alone\"",
                "may_depend_on = []\ndepended_on = \"in tests\"",
                "139: `depended_on` is not `in tests alone`.",
            ),
        ];
        for (old, new, expected) in cases {
            assert_eq!(faults(old, new), [expected]);
        }
    }

    /// Each fault of the lists and the rows read whole is one finding, at the line of its section or its list.
    ///
    /// Scenario: the tree's map is read once for each planted fault that only the whole map shows: a list that names a row twice, a list that names a layer with no section, a section that no list names, a row that names no row, a row that may depend on a row above it, `of_a_context` that names no layer, `of_a_context` on a row that reaches no context, and a second row that holds the contexts.
    ///
    /// Expected behavior:
    /// - each reading gives exactly one finding, with the line and the message that the fault earns.
    #[test]
    fn each_fault_of_the_lists_and_the_rows_read_whole_is_one_finding_at_its_section() {
        let cases = [
            (
                "\"mechanisms\", \"utils\"]\ncontexts",
                "\"mechanisms\", \"utils\", \"utils\"]\ncontexts",
                "10: `rows` names `utils` twice.",
            ),
            (
                "layers = [\"application\",",
                "layers = [\"api\", \"application\",",
                "12: `layers` names `api`, and the map has no `[layer.api]`.",
            ),
            (
                "[context.engine]",
                "[row.extra]\nsays = \"x\"\nholds = \"crates\"\nmay_depend_on = []\n\n[context.engine]",
                "55: `[row.extra]` is not named in `rows`.",
            ),
            (
                "may_depend_on = [\"contexts\", \"formats\", \"utils\"]",
                "may_depend_on = [\"contexts\", \"formats\", \"util\"]",
                "26: `faces` names `util`, which is no row.",
            ),
            (
                "may_depend_on = []\n\n[row.mechanisms]",
                "may_depend_on = [\"faces\"]\n\n[row.mechanisms]",
                "37: `formats` may depend on `faces`, a row above it, and dependencies run downward.",
            ),
            (
                "of_a_context = [\"application\"]",
                "of_a_context = [\"aplication\"]",
                "26: `of_a_context` of `faces` names `aplication`, which is no layer.",
            ),
            (
                "may_depend_on = [\"contexts\", \"formats\", \"utils\"]",
                "may_depend_on = [\"formats\", \"utils\"]",
                "26: `faces` states `of_a_context`, and may depend on no context.",
            ),
            (
                "holds = \"itself\"",
                "holds = \"contexts\"",
                "10: 2 rows hold the contexts, and the contexts need one.",
            ),
        ];
        for (old, new, expected) in cases {
            assert_eq!(faults(old, new), [expected]);
        }
    }

    /// Each fault of the contexts, the layers and the exceptions read whole is one finding, at the line of its section.
    ///
    /// Scenario: the tree's map is read once for each planted fault: a context that names its own layer, one that names no context and one that names no layer, a layer that may depend on a row above the contexts and one on a layer above it, a layer whose only dependents name no row, and an exception that names no row, a layer that is none, and a row with a layer.
    ///
    /// Expected behavior:
    /// - each reading gives exactly one finding, with the line and the message that the fault earns.
    #[test]
    fn each_fault_of_the_contexts_the_layers_and_the_exceptions_is_one_finding_at_its_section() {
        let cases = [
            (
                "[\"engine.ports\", \"engine.domain\"]",
                "[\"engine.ports\", \"session.domain\"]",
                "59: `session` may depend on `session.domain`, which is no layer of another context.",
            ),
            (
                "[\"engine.ports\", \"engine.domain\"]",
                "[\"engin.ports\", \"engine.domain\"]",
                "59: `session` may depend on `engin.ports`, which is no layer of another context.",
            ),
            (
                "[\"engine.ports\", \"engine.domain\"]",
                "[\"engine.port\", \"engine.domain\"]",
                "59: `session` may depend on `engine.port`, which is no layer of another context.",
            ),
            (
                "may_depend_on = [\"ports\", \"domain\", \"utils\"]",
                "may_depend_on = [\"ports\", \"domain\", \"utils\", \"hosts\"]",
                "71: `infrastructure` may depend on `hosts`, which is neither a layer below it nor a row that the contexts may depend on.",
            ),
            (
                "may_depend_on = [\"domain\", \"utils\"]",
                "may_depend_on = [\"domain\", \"utils\", \"application\"]",
                "77: `ports` may depend on `application`, which is neither a layer below it nor a row that the contexts may depend on.",
            ),
            (
                "depended_on_only_by = [\"hosts\"]",
                "depended_on_only_by = [\"host\"]",
                "71: `depended_on_only_by` of `infrastructure` names `host`, which is no row.",
            ),
            (
                "[\"engine.application.run\", \"faces\"]",
                "[\"engine.application.run\", \"facse\"]",
                "120: `tests_of` of `parse-ruff` names `facse`, which is no row, no context and no layer or crate of one.",
            ),
            (
                "[\"engine.application.run\", \"faces\"]",
                "[\"engine.aplication.run\", \"faces\"]",
                "120: `tests_of` of `parse-ruff` names `engine.aplication.run`, which is no row, no context and no layer or crate of one.",
            ),
            (
                "[\"engine.application.run\", \"faces\"]",
                "[\"engine.application.run\", \"faces.application\"]",
                "120: `tests_of` of `parse-ruff` names `faces.application`, which is no row, no context and no layer or crate of one.",
            ),
        ];
        for (old, new, expected) in cases {
            assert_eq!(faults(old, new), [expected]);
        }
    }

    /// A map in which no row holds the contexts says so, among the faults that follow from it.
    ///
    /// Scenario: the row `contexts` of the tree's map is said to hold crates.
    ///
    /// Expected behavior:
    /// - one of the findings, on the line of `rows`, says that 0 rows hold the contexts.
    #[test]
    fn a_map_in_which_no_row_holds_the_contexts_says_so() {
        let found = faults("holds = \"contexts\"", "holds = \"crates\"");

        assert!(
            found.contains(&"10: 0 rows hold the contexts, and the contexts need one.".to_owned()),
            "{found:?}"
        );
    }

    /// A section that is no table, and an entry of a section that is no table, are each one fault.
    ///
    /// Scenario: two maps of three empty lists are read: in the first, line 4 sets `tool` to a number; in the second, line 5 sets the row `hosts` to a number.
    ///
    /// Expected behavior:
    /// - the first gives one finding on line 4, that the entry is not a table of named sections;
    /// - the second gives one finding on line 5, that `hosts` is not a table.
    #[test]
    fn a_section_or_an_entry_that_is_no_table_is_one_fault() {
        let lines = |text: &str| -> Vec<String> {
            read(text).map_or_else(
                |found| {
                    found
                        .into_iter()
                        .map(|finding| format!("{}: {}", finding.line, finding.message))
                        .collect()
                },
                |_| Vec::new(),
            )
        };

        assert_eq!(
            lines("rows = []\ncontexts = []\nlayers = []\ntool = 1\n"),
            ["4: This entry is not a table of named sections."]
        );
        assert_eq!(
            lines("rows = [\"hosts\"]\ncontexts = []\nlayers = []\n[row]\nhosts = 1\n"),
            ["5: `hosts` is not a table."]
        );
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
