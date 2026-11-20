// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each fault of one key or one section of the map, planted in the tree's own.

use super::faults;
use crate::map::read::read;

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
            "127: `engine.application.run.tests` names no row, context, layer or crate.",
        ),
        (
            "[\"engine.application.run\", \"faces\"]",
            "[\"engine..run\", \"faces\"]",
            "127: `engine..run` names no row, context, layer or crate.",
        ),
        (
            "depends_on = \"nothing of the workspace\"",
            "depends_on = \"nothing\"",
            "101: `depends_on` is not `nothing of the workspace`.",
        ),
        (
            "may_depend_on = []\ndepended_on = \"in tests alone\"",
            "may_depend_on = []\ndepended_on = \"in tests\"",
            "141: `depended_on` is not `in tests alone`.",
        ),
    ];
    for (old, new, expected) in cases {
        assert_eq!(faults(old, new), [expected]);
    }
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
