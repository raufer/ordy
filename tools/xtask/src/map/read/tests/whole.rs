// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each fault that only the map read whole shows, planted in the tree's own.

use super::faults;
use crate::map::read::read;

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
            "two crates use.\"\nholds = \"crates\"",
            "two crates use.\"\nholds = \"contexts\"",
            "10: 2 rows hold the contexts, and the contexts need one.",
        ),
    ];
    for (old, new, expected) in cases {
        assert_eq!(faults(old, new), [expected]);
    }
}

/// Each fault of the contexts and the layers read whole is one finding, at the line of its section.
///
/// Scenario: the tree's map is read once for each planted fault: a context that names its own layer, one that names no context and one that names no layer, a layer that may depend on a row above the contexts and one on a layer above it, and a layer whose only dependents name no row.
///
/// Expected behavior:
/// - each reading gives exactly one finding, with the line and the message that the fault earns.
#[test]
fn each_fault_of_the_contexts_and_the_layers_is_one_finding_at_its_section() {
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
    ];
    for (old, new, expected) in cases {
        assert_eq!(faults(old, new), [expected]);
    }
}

/// Each fault of a crate's section, of a tool's list and of an exception is one finding, at the line of its section.
///
/// Scenario: the tree's map is read once for each planted fault: an exception that names no row, a layer that is none, and a row with a layer; a section at a place of two parts in a context, in a context that is none, and in a row that holds crates; a list that names a crate by its word alone, and one that names a layer that is none; a tool's list that names a crate under the row that is one crate; a layer that may depend on itself; and a crate that a list names with no section of its own, in each of the four lists that name crates: a crate's `may_also_depend_on`, once its section is taken out, its `depended_on_only_by`, its `tests_of`, and a tool's `may_depend_on`.
///
/// Expected behavior:
/// - each reading gives exactly one finding, with the line and the message that the fault earns.
#[test]
fn each_fault_of_a_crate_s_section_a_tool_s_list_and_an_exception_is_one_finding() {
    let cases = [
        (
            "[\"engine.application.run\", \"faces\"]",
            "[\"engine.application.run\", \"facse\"]",
            "133: `tests_of` of `engine.infrastructure.parse-ruff` names `facse`, which is no row, no context and no layer or crate of one.",
        ),
        (
            "[\"engine.application.run\", \"faces\"]",
            "[\"engine.aplication.run\", \"faces\"]",
            "133: `tests_of` of `engine.infrastructure.parse-ruff` names `engine.aplication.run`, which is no row, no context and no layer or crate of one.",
        ),
        (
            "[crate.\"engine.domain.rules\"]",
            "[crate.\"engine.domain\"]",
            "116: `[crate.engine.domain]` is at no crate's place.",
        ),
        (
            "[crate.\"engine.domain.rules\"]",
            "[crate.\"engin.domain.rules\"]",
            "116: `[crate.engin.domain.rules]` is at no crate's place.",
        ),
        (
            "[crate.\"engine.domain.rules\"]",
            "[crate.\"faces\"]",
            "116: `[crate.faces]` is at no crate's place.",
        ),
        (
            "may_also_depend_on = [\"engine.domain.facts\"]",
            "may_also_depend_on = [\"facts\"]",
            "108: `may_also_depend_on` names `facts`, which is no crate's place.",
        ),
        (
            "depended_on_only_by = [\"engine.application.run\"]",
            "depended_on_only_by = [\"engine.aplication.run\"]",
            "128: `depended_on_only_by` names `engine.aplication.run`, which is no crate's place.",
        ),
        (
            "[tool.replay]\nmay_depend_on = [\"formats\"]",
            "[tool.replay]\nmay_depend_on = [\"formats.output\"]",
            "159: `may_depend_on` names `formats.output`, which is no crate's place.",
        ),
        (
            "no thread, no environment.\"\nmay_depend_on = []",
            "no thread, no environment.\"\nmay_depend_on = [\"domain\"]",
            "85: `domain` may depend on `domain`, which is neither a layer below it nor a row that the contexts may depend on.",
        ),
        (
            "[\"engine.application.run\", \"faces\"]",
            "[\"engine.application.run\", \"faces.application\"]",
            "133: `tests_of` of `engine.infrastructure.parse-ruff` names `faces.application`, which is no row, no context and no layer or crate of one.",
        ),
        (
            "\n[crate.\"mechanisms.fold\"]\nsays = \"The values that a string may take, as closed formal machinery.\"\n",
            "",
            "133: `may_also_depend_on` names `mechanisms.fold`, and the map has no `[crate.\"mechanisms.fold\"]`, so nothing says what that crate holds.",
        ),
        (
            "depended_on_only_by = [\"engine.application.run\"]",
            "depended_on_only_by = [\"engine.application.walk\"]",
            "128: `depended_on_only_by` names `engine.application.walk`, and the map has no `[crate.\"engine.application.walk\"]`, so nothing says what that crate holds.",
        ),
        (
            "[\"engine.application.run\", \"faces\"]",
            "[\"engine.application.walk\", \"faces\"]",
            "133: `tests_of` names `engine.application.walk`, and the map has no `[crate.\"engine.application.walk\"]`, so nothing says what that crate holds.",
        ),
        (
            "[tool.replay]\nmay_depend_on = [\"formats\"]",
            "[tool.replay]\nmay_depend_on = [\"mechanisms.sum\"]",
            "159: `may_depend_on` names `mechanisms.sum`, and the map has no `[crate.\"mechanisms.sum\"]`, so nothing says what that crate holds.",
        ),
    ];
    for (old, new, expected) in cases {
        assert_eq!(faults(old, new), [expected]);
    }
}

/// A row may name itself, where its crates may depend on one another.
///
/// Scenario: the row `hosts` of the tree's map lists `hosts` first among the rows it may depend on.
///
/// Expected behavior:
/// - the map reads with no fault: a row is refused a row above it, and never itself.
#[test]
fn a_row_may_name_itself() {
    assert_eq!(
        faults(
            "may_depend_on = [\"faces\", \"contexts\", \"formats\", \"mechanisms\", \"utils\"]",
            "may_depend_on = [\"hosts\", \"faces\", \"contexts\", \"formats\", \"mechanisms\", \"utils\"]",
        ),
        Vec::<String>::new()
    );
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

/// A crate that a list names has a section of its own, and a row that is one crate is said by its row.
///
/// Scenario: two maps of a row that is one crate and a row that holds crates are read, each with one tool: in the first the tool may depend on a crate of the second row, which has no section; in the second, on the row that is one crate.
///
/// Expected behavior:
/// - the first gives one finding, on the line of the tool's section, line 15, which names the list, the crate and the section that the map lacks, and whose fix gives the section to add;
/// - the second reads with no fault: the row's own `says` is the crate's.
#[test]
fn a_crate_that_a_list_names_has_a_section_and_a_row_that_is_one_crate_needs_none() {
    let map = |named: &str| {
        format!(
            "rows = [\"formats\", \"utils\"]\ncontexts = []\nlayers = []\n\n[row.formats]\nsays = \"The published language.\"\nholds = \"itself\"\nmay_depend_on = []\n\n[row.utils]\nsays = \"Plumbing.\"\nholds = \"crates\"\nmay_depend_on = []\n\n[tool.replay]\nmay_depend_on = [\"{named}\"]\n"
        )
    };
    let found = |text: &str| -> Vec<String> {
        read(text).map_or_else(
            |found| found.iter().map(ToString::to_string).collect(),
            |_| Vec::new(),
        )
    };

    assert_eq!(
        found(&map("utils.text")),
        [
            "[map] crates/map.toml:15: `may_depend_on` names `utils.text`, and the map has no `[crate.\"utils.text\"]`, so nothing says what that crate holds. — fix: Add `[crate.\"utils.text\"]` with `says = \"...\"`, one sentence of what the crate holds, or remove `utils.text` from `may_depend_on`."
        ]
    );
    assert_eq!(found(&map("formats")), Vec::<String>::new());
}
