// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each fault of one key or one section of the map, planted in the tree's own.

use super::planted::{assert_planted_faults, assert_planted_small, line_of};
use crate::map::read::read;

/// Text that is not TOML is one fault, at the line that stops the reader.
///
/// Scenario: the header `[row.formats]` of the tree's map loses its closing bracket.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the tree's map;
/// - one `[map]` finding, on the header's line, that says the file is not TOML that can be read.
#[test]
fn text_that_is_not_toml_is_one_fault_at_its_line() {
    let found = assert_planted_faults("[row.formats]", "[row.formats");

    assert_eq!(found.len(), 1);
    assert!(
        found[0].starts_with(&format!(
            "{}: The file is not TOML that can be read:",
            line_of("[row.formats]")
        )),
        "{found:?}"
    );
}

/// Each fault of one key or one section planted in the tree's map: the text that it replaces, the text that it plants, and the text of the map on whose line the finding stands with the finding's message.
const KEY_FAULTS: [(&str, &str, (&str, &str)); 15] = [
    (
        "rows = [",
        "extra = 1\nrows = [",
        ("rows = [", "The map has no entry `extra`."),
    ),
    (
        "holds = \"itself\"",
        "holds = \"itself\"\nhold = 1",
        (
            "holds = \"itself\"\nmay_depend_on = []",
            "`formats` has no key `hold`.",
        ),
    ),
    (
        "holds = \"itself\"",
        "holds = \"one\"",
        (
            "holds = \"itself\"",
            "`holds` is not one of `crates`, `itself` and `contexts`.",
        ),
    ),
    (
        "says = \"The published language: one crate, and its folder is its row.\"\n",
        "",
        ("[row.formats]", "`formats` has no `says`."),
    ),
    (
        "says = \"The published language: one crate, and its folder is its row.\"",
        "says = 1",
        (
            "says = \"The published language: one crate, and its folder is its row.\"",
            "`says` is not a string.",
        ),
    ),
    (
        "holds = \"itself\"\n",
        "",
        ("[row.formats]", "`formats` has no `holds`."),
    ),
    (
        "holds = \"itself\"\nmay_depend_on = []\n",
        "holds = \"itself\"\n",
        ("[row.formats]", "`formats` has no `may_depend_on`."),
    ),
    (
        "may_depend_on = [\"formats\", \"mechanisms\", \"utils\"]",
        "may_depend_on = \"utils\"",
        (
            "may_depend_on = [\"formats\", \"mechanisms\", \"utils\"]",
            "This value is not a list of strings.",
        ),
    ),
    (
        "[\"engine.ports\", \"engine.domain\"]",
        "[\"engine.ports\", \"domain\"]",
        (
            "[\"engine.ports\", \"engine.domain\"]",
            "`domain` names no layer of a context.",
        ),
    ),
    (
        "[\"engine.application.run\", \"faces\"]",
        "[\"engine.application.run.tests\", \"faces\"]",
        (
            "tests_of = [\"engine.application.run\", \"faces\"]",
            "`engine.application.run.tests` names no row, context, layer or crate.",
        ),
    ),
    (
        "[\"engine.application.run\", \"faces\"]",
        "[\"engine..run\", \"faces\"]",
        (
            "tests_of = [\"engine.application.run\", \"faces\"]",
            "`engine..run` names no row, context, layer or crate.",
        ),
    ),
    (
        "depends_on = \"nothing of the workspace\"",
        "depends_on = \"nothing\"",
        (
            "depends_on = \"nothing of the workspace\"",
            "`depends_on` is not `nothing of the workspace`.",
        ),
    ),
    (
        "may_depend_on = []\ndepended_on = \"in tests alone\"",
        "may_depend_on = []\ndepended_on = \"in tests\"",
        (
            "may_depend_on = []\ndepended_on = \"in tests alone\"",
            "`depended_on` is not `in tests alone`.",
        ),
    ),
    (
        "says = \"What one file says, from its bytes alone, and nothing of where the file stands or of any other file.\"\n",
        "",
        (
            "[crate.\"engine.domain.facts\"]",
            "`engine.domain.facts` has no `says`.",
        ),
    ),
    (
        "says = \"What one file says, from its bytes alone, and nothing of where the file stands or of any other file.\"",
        "says = 1",
        (
            "says = \"What one file says, from its bytes alone, and nothing of where the file stands or of any other file.\"",
            "`says` is not a string.",
        ),
    ),
];

/// Each fault of one key or one section is one finding, at the line of that key or that section.
///
/// Scenario: the tree's map is read once for each planted fault of `KEY_FAULTS`, of a key or a section: an entry of no kind at the top, an unknown key, a `holds` of no kind, a missing `says`, a `says` that is no string, a missing `holds`, a missing `may_depend_on`, a list that is a string, a context's entry that names no layer, an exception with four parts and one with an empty part, a `depends_on` with another value, a `depended_on` with another value, a crate's section with no `says`, and a crate's `says` that is no string.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the tree's map;
/// - each reading gives exactly one finding, with the line and the message that the fault earns;
/// - a fault of a value is on the value's line, and a missing key on the line of its section's name.
#[test]
fn each_fault_of_a_key_or_a_section_is_one_finding_at_its_line() {
    for (old, new, (at, message)) in KEY_FAULTS {
        assert_eq!(
            assert_planted_faults(old, new),
            [format!("{}: {message}", line_of(at))]
        );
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
/// - each text that the scenario replaces stands in the tree's map;
/// - one `[map]` finding on line 1, that the map has no list `contexts`;
/// - no finding for the two context sections that the missing list no longer names.
#[test]
fn a_missing_list_is_one_fault_and_no_other_is_reported() {
    assert_eq!(
        assert_planted_faults("contexts = [\"engine\", \"session\"]\n", ""),
        ["1: The map has no list `contexts`."]
    );
}

/// A crate's section that states no `says` is one fault, and a section may hold `says` alone.
///
/// Scenario: two maps of one row that is one crate are read, each with a section for a crate of a second row, which holds crates: in the first that section states that the crate depends on nothing of the workspace, and no `says`; in the second it states `says` and no other key.
///
/// Expected behavior:
/// - the first gives one finding, on the line of the section's name, line 15, that the crate's section has no `says`;
/// - the second reads with no fault.
#[test]
fn a_crate_s_section_that_states_no_says_is_one_fault_and_one_may_hold_says_alone() {
    let map = |keys: &str| {
        format!(
            "rows = [\"formats\", \"utils\"]\ncontexts = []\nlayers = []\n\n[row.formats]\nsays = \"The published language.\"\nholds = \"itself\"\nmay_depend_on = []\n\n[row.utils]\nsays = \"Plumbing.\"\nholds = \"crates\"\nmay_depend_on = []\n\n[crate.\"utils.text\"]\n{keys}\n"
        )
    };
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
        lines(&map("depends_on = \"nothing of the workspace\"")),
        ["15: `utils.text` has no `says`."]
    );
    assert_eq!(
        lines(&map("says = \"What a text holds.\"")),
        Vec::<String>::new()
    );
}

/// A `says` that holds no letter and no digit is one fault at its line, in a row, a context, a layer, a crate and a tool alike.
///
/// Scenario: a small map of every kind of section is read once for each of its five kinds with that section's `says` made empty; then with the row's `says` made three spaces, and made marks alone; then with it made one letter, and one digit.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the small map;
/// - each of the five empty lines is one finding, at the line of that `says`, which names the section and says that the line holds no word, with the fix to write one sentence;
/// - the line of spaces and the line of marks are each the same finding as the empty one of the row;
/// - one letter, and one digit, is a word: the map reads with no fault.
#[test]
fn a_says_that_holds_no_word_is_one_fault_at_its_line_in_every_kind_of_section() {
    let no_word = |line: u32, name: &str| {
        vec![format!(
            "[map] crates/map.toml:{line}: `says` of `{name}` holds no word. — fix: Write in `says` one sentence of what `{name}` holds."
        )]
    };

    for (said, line, name) in [
        ("says = \"Plumbing.\"", 16, "utils"),
        ("says = \"The engine.\"", 21, "engine"),
        ("says = \"The pure core.\"", 25, "domain"),
        ("says = \"What a text holds.\"", 29, "utils.text"),
        ("says = \"The comparers.\"", 32, "replay"),
    ] {
        assert_eq!(
            assert_planted_small(said, "says = \"\""),
            no_word(line, name),
            "{name}"
        );
    }
    for marks in ["says = \"   \"", "says = \"—: …\""] {
        assert_eq!(
            assert_planted_small("says = \"Plumbing.\"", marks),
            no_word(16, "utils"),
            "{marks}"
        );
    }
    for word in ["says = \"a\"", "says = \"7\""] {
        assert_eq!(
            assert_planted_small("says = \"Plumbing.\"", word),
            Vec::<String>::new(),
            "{word}"
        );
    }
}

/// A tool's section states `says`, as a crate's does.
///
/// Scenario: the small map is read as it stands, where its tool states `says`; then with that line taken out.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the small map;
/// - as it stands, the map reads with no fault;
/// - without the line, one finding at the line of the tool's section, line 31, that the tool has no `says`, with the fix to add it.
#[test]
fn a_tool_s_section_states_says_as_a_crate_s_does() {
    assert_eq!(assert_planted_small("", ""), Vec::<String>::new());
    assert_eq!(
        assert_planted_small("says = \"The comparers.\"\n", ""),
        [
            "[map] crates/map.toml:31: `replay` has no `says`. — fix: Add `says = \"...\"` to `replay`."
        ]
    );
}

/// A crate's place written with no quotes is one fault, which says to quote it.
///
/// Scenario: the small map is read with the header of its crate's section written with no quotes, so that TOML reads its dot as a table inside a section named `utils`.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the small map;
/// - one finding at the header's line, line 28, which names the place as it was meant and says that a crate's place is one key, with the fix to write it in quotes;
/// - no second finding says that `utils` has no `says`, or that it has no key `text`.
#[test]
fn a_crate_s_place_written_with_no_quotes_is_one_fault_that_says_to_quote_it() {
    assert_eq!(
        assert_planted_small("[crate.\"utils.text\"]", "[crate.utils.text]"),
        [
            "[map] crates/map.toml:28: `[crate.utils.text]` is written with no quotes, so TOML reads each dot of it as a table inside the one before, and a crate's place is one key. — fix: Write the place in quotes: `[crate.\"utils.text\"]`."
        ]
    );
}
