// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the recorded runs of `listed` say: the place of a finding, the
//! runner's names of the tests of one file, the note of the tests that
//! trailers admit, and the tests that the findings of a case name.

use crate::known::recorded;

/// The findings' place for a test of the crate `importa-formats`.
pub(super) const FORMATS: &str = "[TEST-016] crates/formats/Cargo.toml:1";

/// The eight tests of `crates/formats/src/output/tests/line.rs`, as the
/// runner names them in the binary `importa-formats`, by name.
pub(super) const OF_THE_LINE: [&str; 8] = [
    "importa-formats output::tests::line::a_line_escapes_every_character_that_the_page_names_and_no_character_beside_them",
    "importa-formats output::tests::line::a_line_holds_no_control_character_raw_nor_a_quotation_mark_unescaped",
    "importa-formats output::tests::line::a_refusal_made_before_a_leaf_read_its_words_carries_no_args",
    "importa-formats output::tests::line::a_refusal_s_line_holds_error_and_fix_and_no_result",
    "importa-formats output::tests::line::a_result_exits_with_success_and_a_refusal_with_the_class_of_its_code",
    "importa-formats output::tests::line::a_result_s_line_holds_the_fields_of_the_page_in_order",
    "importa-formats output::tests::line::every_line_meets_the_committed_schema_which_admits_an_added_field",
    "importa-formats output::tests::line::no_object_of_a_line_is_closed_in_the_schema",
];

/// The note of a run in which `went` of the `ran` tests that the base runs
/// went, each with its trailer.
pub(super) fn admitted(went: usize, ran: usize) -> String {
    format!(
        "note: `listed` found {went} of the {ran} test(s) that the runner runs at the base not run in the change, each named by a `Test-Change` trailer with its reason."
    )
}

/// The tests that the findings of a recorded case name, each as its binary
/// and its name, in the order of the findings.
pub(super) fn named(case: &str) -> Vec<String> {
    recorded(case)
        .run()
        .out
        .iter()
        .map(|line| {
            let (_, after) = line.split_once("the test `").unwrap_or_default();
            let (name, after) = after.split_once("` of `").unwrap_or_default();
            let (binary, _) = after.split_once('`').unwrap_or_default();
            format!("{binary} {name}")
        })
        .collect()
}
