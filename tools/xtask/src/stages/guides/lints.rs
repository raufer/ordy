// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints that the repository's own tool holds, by id: the one table in
//! which a lint id that a hub names resolves.
//!
//! Each id is the constant of the part that reports it, so that the table
//! and the lint never differ. `OUT-001` has none: Clippy holds it, through
//! the lists of `clippy.toml`. A lint enters the table in the change that
//! brings it.
//!
//! A word of a lint id's form is a lint id when its family, the capitals
//! before its `-`, is one of [`FAMILIES`], a fixed list: `WORD-002` is a
//! lint id before the change that brings its lint, and names no lint until
//! then, while `PEP-484` is none. A lint of a family that the list lacks
//! brings its family in the same change.

use crate::changelog::{form, owed};
use crate::doctor;
use crate::r#gen;
use crate::known::{growth, weakened};
use crate::map::{gives, hosts, judge, place};
use crate::rules::{inherit, lone, name, size, time, tracked};
use crate::stages::dependencies::deny;
use crate::stages::guides::{allowance, beside, claims, shape};
use crate::stages::source::{oracle, scenario, suppression, unsafe_code};
use crate::upstream::ledger;

/// Where the table is, from the tool's folder, as a finding names it.
pub const PATH: &str = "src/stages/guides/lints.rs";

/// The id of every lint that the tool holds.
pub const LINTS: [&str; 32] = [
    form::LINT,
    owed::LINT,
    claims::ID,
    allowance::ID,
    shape::ID,
    beside::ID,
    growth::LINT,
    inherit::LINT,
    suppression::LINT,
    gives::LINT,
    place::LINT,
    judge::PAST,
    judge::ALONE,
    judge::ROW_ALONE,
    deny::SUPPLIERS,
    hosts::LINT,
    judge::TESTS_ALONE,
    name::LINT,
    "OUT-001",
    r#gen::OUT_003,
    doctor::LINT,
    size::FILE_LINT,
    size::FOLDER_LINT,
    lone::LINT,
    scenario::LINT,
    weakened::LINT,
    oracle::LINT,
    time::LINT,
    tracked::IGNORED_LINT,
    tracked::OPTION_LINT,
    unsafe_code::LINT,
    ledger::LINT,
];

/// Returns whether the table holds `id`.
#[must_use]
pub fn holds(id: &str) -> bool {
    LINTS.contains(&id)
}

/// The families of the repository's lints: what stands before the `-` of a
/// lint id. The list is fixed, and holds the family of a lint that is yet to
/// come.
pub const FAMILIES: [&str; 15] = [
    "MAP", "KNOWN", "TEST", "STRUCT", "NAME", "LINTS", "UNSAFE", "GUIDE", "WORD", "LAW",
    "UPSTREAM", "PIN", "OUT", "CHANGE", "TREE",
];

/// Returns whether `word`, which has a lint id's form, is of a family of
/// [`FAMILIES`]: whether it is a lint id at all.
#[must_use]
pub fn of_a_family(word: &str) -> bool {
    word.split_once('-')
        .is_some_and(|(family, _)| FAMILIES.contains(&family))
}

#[cfg(test)]
mod tests {
    use super::{FAMILIES, LINTS, holds, of_a_family};

    /// The table holds the id of each lint that the tool reports, each once.
    ///
    /// Scenario: the table is read whole.
    ///
    /// Expected behavior:
    /// - it holds these thirty-two ids, in this order, and no other.
    #[test]
    fn the_table_holds_the_id_of_each_lint_that_the_tool_reports() {
        assert_eq!(
            LINTS,
            [
                "CHANGE-001",
                "CHANGE-002",
                "GUIDE-001",
                "GUIDE-002",
                "GUIDE-003",
                "GUIDE-009",
                "KNOWN-001",
                "LINTS-001",
                "LINTS-002",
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
                "TEST-005",
                "TEST-016",
                "TEST-017",
                "TEST-027",
                "TREE-001",
                "TREE-002",
                "UNSAFE-001",
                "UPSTREAM-001",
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
                "MAP", "KNOWN", "TEST", "STRUCT", "NAME", "LINTS", "UNSAFE", "GUIDE", "WORD",
                "LAW", "UPSTREAM", "PIN", "OUT", "CHANGE", "TREE",
            ]
        );
        for id in LINTS {
            assert!(of_a_family(id), "{id}");
        }
    }

    /// An id resolves when the table holds it, and a word is a lint id when its family is one of the fixed list, whether the table holds an id of that family or none.
    ///
    /// Scenario: an id of the table; five ids of families of which the table holds another id; two ids of families of the list of which the table holds no id; four words of a lint id's form whose family is none of the list, one of them in small letters; and a word with no `-`.
    ///
    /// Expected behavior:
    /// - `MAP-001` is held, and is of a family;
    /// - `MAP-999`, `GUIDE-999`, `TEST-999`, `CHANGE-999` and `UNSAFE-999` are of a family, and are not held;
    /// - `WORD-002` and `LAW-001` are of a family, and are not held;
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
        for id in ["WORD-002", "LAW-001"] {
            assert!(of_a_family(id) && !holds(id), "{id}");
        }
        for word in [
            "PEP-484", "SHA-512", "ECMA-404", "ZZZ-001", "map-001", "MAP",
        ] {
            assert!(!of_a_family(word), "{word}");
        }
    }
}
