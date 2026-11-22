// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of lints, held whole: its ids, their order, the families, and
//! what each row states.

use super::own::OWN_FINDINGS;
use super::{FAMILIES, Reported, TABLE, holds, of_a_family, row};

/// The ids of the table, in its order.
fn ids() -> Vec<&'static str> {
    TABLE.iter().map(|lint| lint.id).collect()
}

/// The table holds one row for each lint that the tool reports, in the order of the ids, each with the hub that states its rule.
///
/// Scenario: the table is read whole: the id and the hub of each row.
///
/// Expected behavior:
/// - it holds these ids, in this order, and no other;
/// - each row names the hub written beside its id.
#[test]
fn the_table_holds_the_id_of_each_lint_that_the_tool_reports_in_order() {
    let changelog = "tools/xtask/src/changelog/AGENTS.md";
    let release = "tools/xtask/src/changelog/release/AGENTS.md";
    let guides = "tools/xtask/src/stages/guides/AGENTS.md";
    let skills = "tools/xtask/src/stages/guides/skills/AGENTS.md";
    let standing = "tools/xtask/src/stages/guides/standing/AGENTS.md";
    let words = "tools/xtask/src/stages/guides/words/AGENTS.md";
    let known = "tools/xtask/src/known/AGENTS.md";
    let map = "tools/xtask/src/map/AGENTS.md";
    let rules = "tools/xtask/src/rules/AGENTS.md";
    let source = "tools/xtask/src/stages/source/AGENTS.md";
    let tool = "tools/xtask/AGENTS.md";
    let rows: Vec<(&str, &str)> = TABLE.iter().map(|lint| (lint.id, lint.hub)).collect();

    assert_eq!(
        rows,
        [
            ("CHANGE-001", changelog),
            ("CHANGE-002", changelog),
            ("CHANGE-003", release),
            ("CHANGE-004", release),
            ("GUIDE-001", guides),
            ("GUIDE-002", guides),
            ("GUIDE-003", guides),
            ("GUIDE-004", skills),
            ("GUIDE-005", standing),
            ("GUIDE-007", standing),
            ("GUIDE-009", guides),
            ("GUIDE-011", standing),
            ("KNOWN-001", known),
            ("LINTS-001", rules),
            ("LINTS-002", source),
            ("MAP-001", map),
            ("MAP-002", map),
            ("MAP-003", map),
            ("MAP-004", map),
            ("MAP-005", map),
            ("MAP-006", map),
            ("MAP-007", map),
            ("MAP-012", map),
            ("NAME-004", rules),
            ("OUT-001", "AGENTS.md"),
            ("OUT-003", tool),
            ("PIN-001", tool),
            ("STRUCT-001", rules),
            ("STRUCT-005", source),
            ("STRUCT-006", rules),
            ("STRUCT-009", rules),
            ("TEST-005", source),
            ("TEST-016", known),
            ("TEST-017", source),
            ("TEST-027", rules),
            ("TREE-001", rules),
            ("TREE-002", rules),
            ("UNSAFE-001", source),
            ("UPSTREAM-001", "tools/xtask/src/upstream/AGENTS.md"),
            ("WORD-002", words),
            ("WORD-003", words),
        ]
    );
}

/// The families are a fixed list of fifteen, which holds the family of each id of the table.
///
/// Scenario: the list is read whole, and the family of each id of the table is looked for in it.
///
/// Expected behavior:
/// - the list holds these fifteen families, in this order, and no other;
/// - each id of the table is of a family of the list.
#[test]
fn the_families_are_a_fixed_list_that_holds_the_family_of_each_id_of_the_table() {
    assert_eq!(
        FAMILIES,
        [
            "MAP", "KNOWN", "TEST", "STRUCT", "NAME", "LINTS", "UNSAFE", "GUIDE", "WORD", "LAW",
            "UPSTREAM", "PIN", "OUT", "CHANGE", "TREE",
        ]
    );
    for id in ids() {
        assert!(of_a_family(id), "{id}");
    }
}

/// An id resolves when the table holds it, and a word is a lint id when its family is one of the fixed list, whether the table holds an id of that family or none.
///
/// Scenario: an id of the table; five ids of families of which the table holds another id; one id of a family of the list of which the table holds no id; four words of a lint id's form whose family is none of the list, one of them in small letters; and a word with no `-`.
///
/// Expected behavior:
/// - `MAP-001` is held, and is of a family;
/// - `MAP-999`, `GUIDE-999`, `TEST-999`, `CHANGE-999` and `UNSAFE-999` are of a family, and are not held;
/// - `LAW-001` is of a family, and is not held;
/// - `PEP-484`, `SHA-512`, `ECMA-404` and `ZZZ-001` are of no family, and neither is `map-001` nor `MAP`.
#[test]
fn an_id_resolves_in_the_table_and_a_word_is_an_id_by_the_fixed_list_of_families() {
    assert!(holds("MAP-001") && of_a_family("MAP-001"));
    for id in [
        "MAP-999",
        "GUIDE-999",
        "TEST-999",
        "CHANGE-999",
        "UNSAFE-999",
    ] {
        assert!(of_a_family(id) && !holds(id), "{id}");
    }
    assert!(of_a_family("LAW-001") && !holds("LAW-001"));
    for word in [
        "PEP-484", "SHA-512", "ECMA-404", "ZZZ-001", "map-001", "MAP",
    ] {
        assert!(!of_a_family(word), "{word}");
    }
}

/// Every row states what its lint holds and how it is mended as one sentence each, and names a hub.
///
/// Scenario: each row of the table is read.
///
/// Expected behavior:
/// - what a row holds and how it is mended each open with a capital, close with a full stop, and hold no line break;
/// - the hub a row names is a path that ends `AGENTS.md`;
/// - a row is found by its id, and by no other.
#[test]
fn every_row_states_what_it_holds_and_how_it_is_mended_and_names_a_hub() {
    let sentence = |text: &str| {
        text.starts_with(|first: char| first.is_ascii_uppercase())
            && text.ends_with('.')
            && !text.contains('\n')
    };
    for lint in TABLE {
        assert!(sentence(lint.holds), "{}: {}", lint.id, lint.holds);
        assert!(sentence(lint.mend), "{}: {}", lint.id, lint.mend);
        assert!(lint.hub.ends_with("AGENTS.md"), "{}: {}", lint.id, lint.hub);
        assert_eq!(row(lint.id), Some(lint));
    }
}

/// One lint alone is reported under the codes of an outside tool, and the row names them.
///
/// Scenario: what each row's findings are reported as is read.
///
/// Expected behavior:
/// - `OUT-001` is reported as Clippy's five codes, in this order;
/// - every other row is reported under its own id.
#[test]
fn one_lint_alone_is_reported_under_the_codes_of_an_outside_tool() {
    for lint in TABLE {
        let wanted = if lint.id == "OUT-001" {
            Reported::As(&[
                "clippy::print_stdout",
                "clippy::print_stderr",
                "clippy::dbg_macro",
                "clippy::exit",
                "clippy::disallowed_methods",
            ])
        } else {
            Reported::Own
        };
        assert_eq!(lint.reported, wanted, "{}", lint.id);
    }
}

/// The table of own findings holds each word that the tool reports one under, in the order of the words, each with what reports it and the hub that states it.
///
/// Scenario: the table of own findings is read whole: the word, what reports it and the hub of each.
///
/// Expected behavior:
/// - it holds these thirteen words, in this order, and no other;
/// - each names what reports it, a stage, a command or the tool's tests, and the hub written beside its word;
/// - no word is a lint id of the table.
#[test]
fn the_table_of_own_findings_holds_each_word_with_what_reports_it_and_its_hub() {
    let ci = "tools/xtask/src/ci/AGENTS.md";
    let changelog = "tools/xtask/src/changelog/AGENTS.md";
    let map = "tools/xtask/src/map/AGENTS.md";
    let owned: Vec<(&str, &str, &str)> = OWN_FINDINGS
        .iter()
        .map(|own| (own.word, own.by, own.hub))
        .collect();

    assert_eq!(
        owned,
        [
            ("ci", "the tool's tests, of the workflow's shape", ci),
            ("deny", "the stage `deny`", map),
            (
                "drift",
                "the command `drift`",
                "tools/xtask/src/ci/drift/AGENTS.md"
            ),
            ("gen", "the command `gen`", "tools/xtask/AGENTS.md"),
            (
                "known",
                "the stage `known`",
                "tools/xtask/src/known/AGENTS.md"
            ),
            (
                "land",
                "the command `land`",
                "tools/xtask/src/land/AGENTS.md"
            ),
            ("map", "the stage `map`", map),
            ("release", "the command `release`", changelog),
            (
                "rewrite",
                "the stages that run tests",
                "tools/xtask/src/stages/AGENTS.md"
            ),
            ("schemas", "the stage `schemas`", "tools/xtask/AGENTS.md"),
            (
                "semantic",
                "the command `semantic` and the stage `semantic-files`",
                "tools/xtask/src/semantic/AGENTS.md"
            ),
            (
                "source",
                "the stage `source`",
                "tools/xtask/src/stages/source/AGENTS.md"
            ),
            ("surfaces", "the stage `changelog`", changelog),
        ]
    );
    assert!(OWN_FINDINGS.iter().all(|own| !holds(own.word)));
}
