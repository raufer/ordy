// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of lints, held whole: its ids, their order, the families, and
//! what each row states.

use super::{FAMILIES, Reported, TABLE, holds, of_a_family, row};

/// The ids of the table, in its order.
fn ids() -> Vec<&'static str> {
    TABLE.iter().map(|lint| lint.id).collect()
}

/// The table holds the id of each lint that the tool reports, each once, in the order of the ids.
///
/// Scenario: the table is read whole.
///
/// Expected behavior:
/// - it holds these thirty-four ids, in this order, and no other.
#[test]
fn the_table_holds_the_id_of_each_lint_that_the_tool_reports_in_order() {
    assert_eq!(
        ids(),
        [
            "CHANGE-001",
            "CHANGE-002",
            "GUIDE-001",
            "GUIDE-002",
            "GUIDE-003",
            "GUIDE-004",
            "GUIDE-005",
            "GUIDE-007",
            "GUIDE-009",
            "GUIDE-011",
            "KNOWN-001",
            "LINTS-001",
            "MAP-001",
            "MAP-002",
            "MAP-003",
            "MAP-004",
            "MAP-005",
            "MAP-006",
            "MAP-007",
            "MAP-012",
            "NAME-004",
            "OUT-001",
            "OUT-003",
            "PIN-001",
            "STRUCT-001",
            "STRUCT-006",
            "STRUCT-009",
            "TEST-016",
            "TEST-027",
            "TREE-001",
            "TREE-002",
            "UPSTREAM-001",
            "WORD-002",
            "WORD-003",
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
/// Scenario: an id of the table; four ids of families of which the table holds another id; two ids of families of the list of which the table holds no id; four words of a lint id's form whose family is none of the list, one of them in small letters; and a word with no `-`.
///
/// Expected behavior:
/// - `MAP-001` is held, and is of a family;
/// - `MAP-999`, `GUIDE-999`, `TEST-017` and `CHANGE-999` are of a family, and are not held;
/// - `LAW-001` and `UNSAFE-001` are of a family, and are not held;
/// - `PEP-484`, `SHA-512`, `ECMA-404` and `ZZZ-001` are of no family, and neither is `map-001` nor `MAP`.
#[test]
fn an_id_resolves_in_the_table_and_a_word_is_an_id_by_the_fixed_list_of_families() {
    assert!(holds("MAP-001") && of_a_family("MAP-001"));
    for id in ["MAP-999", "GUIDE-999", "TEST-017", "CHANGE-999"] {
        assert!(of_a_family(id) && !holds(id), "{id}");
    }
    for id in ["LAW-001", "UNSAFE-001"] {
        assert!(of_a_family(id) && !holds(id), "{id}");
    }
    for word in [
        "PEP-484", "SHA-512", "ECMA-404", "ZZZ-001", "map-001", "MAP",
    ] {
        assert!(!of_a_family(word), "{word}");
    }
}

/// Every row states what its lint holds and how it is mended as one sentence each, and names a hub.
///
/// Scenario: each of the thirty-four rows is read.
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
