// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of surfaces: what a row holds, each fault of the table with
//! its finding, and which paths a pin names.

use super::{Surface, Table, Tier, matches, read, unread};

/// Where the table lies, from the root.
const PATH: &str = "tools/xtask/surfaces.toml";

/// A table of two rows: a stable surface with two pins, and one in preview
/// that no committed file pins.
const WHOLE: &str = "# The surfaces.\n[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\npins = [\"crates/formats/schemas/output.v1.json\", \"crates/faces/cli/tests/it/goldens/json/*.json\"]\n\n[[surface]]\nname = \"registry.v2\"\ntier = \"preview\"\npins = []\n";

/// Returns each fault of `text` as the line that `verify` prints.
fn faults(text: &str) -> Vec<String> {
    read(PATH, text)
        .expect_err("the table has a fault")
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A table states each surface's name, its tier and its pins, in the order
/// of the file.
///
/// Scenario: a table of two rows, the first stable with two pins, at line 2,
/// the second in preview with none, at line 7.
///
/// Expected behavior:
/// - the table reads, and holds its own path;
/// - the rows are those two, in the order of the file, each with its line;
/// - the names are `output.v1` and `registry.v2`, in that order.
#[test]
fn a_table_states_each_surface_s_name_its_tier_and_its_pins() {
    let table = read(PATH, WHOLE).expect("the table reads");

    assert_eq!(
        table,
        Table {
            path: PATH.to_owned(),
            rows: vec![
                Surface {
                    name: "output.v1".to_owned(),
                    tier: Tier::Stable,
                    pins: vec![
                        "crates/formats/schemas/output.v1.json".to_owned(),
                        "crates/faces/cli/tests/it/goldens/json/*.json".to_owned(),
                    ],
                    line: 2,
                },
                Surface {
                    name: "registry.v2".to_owned(),
                    tier: Tier::Preview,
                    pins: Vec::new(),
                    line: 7,
                },
            ],
        }
    );
    assert_eq!(table.names(), ["output.v1", "registry.v2"]);
}

/// A table with no row reads, and holds no surface.
///
/// Scenario: an empty text, and a text of one comment.
///
/// Expected behavior:
/// - each reads as a table with no row.
#[test]
fn a_table_with_no_row_reads_and_holds_no_surface() {
    for text in ["", "# No surface yet.\n"] {
        assert_eq!(
            read(PATH, text).map(|table| table.rows),
            Ok(Vec::new()),
            "{text:?}"
        );
    }
}

/// A table that is not TOML is one finding at the faulty line.
///
/// Scenario: a table whose third line opens a text and never closes it.
///
/// Expected behavior:
/// - one `[surfaces]` finding at line 3, which says that the table is not
///   TOML that can be read.
#[test]
fn a_table_that_is_not_toml_is_one_finding_at_the_faulty_line() {
    let found = faults("[[surface]]\ntier = \"stable\"\nname = \"output.v1\npins = []\n");

    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with(
            "[surfaces] tools/xtask/surfaces.toml:3: The table of surfaces is not TOML that can be read: "
        ),
        "{found:?}"
    );
    assert!(
        found[0].ends_with(" — fix: Correct the TOML at this line."),
        "{found:?}"
    );
}

/// An entry at the top that is not the list of surfaces is a finding.
///
/// Scenario: a table with a key `surfaces` at its top, at line 1; a table
/// whose `surface` is a text; and a table whose `surface` is a list of a
/// number.
///
/// Expected behavior:
/// - each is one finding at line 1, which names the entry or says that an
///   entry of `surface` is not a table, and says how a row is written.
#[test]
fn an_entry_at_the_top_that_is_not_the_list_of_surfaces_is_a_finding() {
    let written = "Write each surface as `[[surface]]` with its `name`, its `tier`, `stable` or `preview`, and its `pins`, a list of paths from the repository's root.";

    assert_eq!(
        faults("surfaces = []\n"),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:1: The table of surfaces has no entry `surfaces` of this form. — fix: {written}"
        )]
    );
    assert_eq!(
        faults("surface = \"output.v1\"\n"),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:1: The table of surfaces has no entry `surface` of this form. — fix: {written}"
        )]
    );
    assert_eq!(
        faults("surface = [1]\n"),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:1: An entry of `surface` is not a table. — fix: {written}"
        )]
    );
}

/// A row with a key that is not one of the three is a finding at the key.
///
/// Scenario: a whole row that also states `globs`, at line 5.
///
/// Expected behavior:
/// - one finding at line 5, which names the key and the three that a row
///   holds.
#[test]
fn a_row_with_a_key_that_is_not_one_of_the_three_is_a_finding_at_the_key() {
    assert_eq!(
        faults("[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\npins = []\nglobs = []\n"),
        [
            "[surfaces] tools/xtask/surfaces.toml:5: A surface has no key `globs`. — fix: Remove it, or spell it as one of `name`, `tier` and `pins`."
        ]
    );
}

/// A row that lacks one of its three keys is a finding at the row.
///
/// Scenario: three tables, each of one row at line 2 that lacks one key: its
/// `name`, its `tier`, its `pins`.
///
/// Expected behavior:
/// - each is one finding at line 2, which names the missing key and says
///   what to give it.
#[test]
fn a_row_that_lacks_one_of_its_three_keys_is_a_finding_at_the_row() {
    assert_eq!(
        faults("# A table.\n[[surface]]\ntier = \"stable\"\npins = []\n"),
        [
            "[surfaces] tools/xtask/surfaces.toml:2: A surface states no `name`. — fix: Give `name` the surface's name as `docs/versioning.md` lists it, as a text of one line."
        ]
    );
    assert_eq!(
        faults("# A table.\n[[surface]]\nname = \"output.v1\"\npins = []\n"),
        [
            "[surfaces] tools/xtask/surfaces.toml:2: A surface states no `tier`. — fix: Give `tier` one of `stable` and `preview`, as a text."
        ]
    );
    assert_eq!(
        faults("# A table.\n[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\n"),
        [
            "[surfaces] tools/xtask/surfaces.toml:2: A surface states no `pins`. — fix: Give `pins` a list of paths from the repository's root, with `/` between their names, and `[]` when no committed file pins the surface alone."
        ]
    );
}

/// A name that is not a text of one line is a finding at the key.
///
/// Scenario: rows whose `name`, at line 2, is an empty text, a text of
/// spaces, a text of two lines, and a number.
///
/// Expected behavior:
/// - each is one finding at line 2, which says that the name is not a text
///   of one line.
#[test]
fn a_name_that_is_not_a_text_of_one_line_is_a_finding_at_the_key() {
    for name in ["\"\"", "\"  \"", "\"output\\nv1\"", "\"output\\rv1\"", "1"] {
        assert_eq!(
            faults(&format!(
                "[[surface]]\nname = {name}\ntier = \"stable\"\npins = []\n"
            )),
            [
                "[surfaces] tools/xtask/surfaces.toml:2: A surface states a `name` that is not a text of one line. — fix: Give `name` the surface's name as `docs/versioning.md` lists it, as a text of one line."
            ],
            "{name}"
        );
    }
}

/// A tier that is neither of the two is a finding at the key.
///
/// Scenario: rows whose `tier`, at line 3, is `internal`, `Stable`, and a
/// boolean; and a row for each of the two tiers.
///
/// Expected behavior:
/// - each of the first three is one finding at line 3, which names the two
///   tiers;
/// - `stable` and `preview` each read, as their tier.
#[test]
fn a_tier_that_is_neither_of_the_two_is_a_finding_at_the_key() {
    let row = |tier: &str| format!("[[surface]]\nname = \"output.v1\"\ntier = {tier}\npins = []\n");

    for tier in ["\"internal\"", "\"Stable\"", "true"] {
        assert_eq!(
            faults(&row(tier)),
            [
                "[surfaces] tools/xtask/surfaces.toml:3: A surface states a `tier` that is no tier. — fix: Give `tier` one of `stable` and `preview`, as a text."
            ],
            "{tier}"
        );
    }
    let tier_of = |tier: &str| read(PATH, &row(tier)).expect("the table reads").rows[0].tier;
    assert_eq!(tier_of("\"stable\""), Tier::Stable);
    assert_eq!(tier_of("\"preview\""), Tier::Preview);
}

/// Pins that are not a list of paths from the root are findings, one for
/// each faulty pin.
///
/// Scenario: a row whose `pins`, at line 4, is a text; and a row whose list
/// holds, one a line from line 5, a path, a path from the system's root, a
/// path that climbs out, a path with a backslash, an empty text and a
/// number.
///
/// Expected behavior:
/// - the first is one finding at line 4, which says that the pins are not a
///   list;
/// - the second is one finding for each of the five faulty pins, at lines 6
///   to 10, and none for the path at line 5.
#[test]
fn pins_that_are_not_a_list_of_paths_from_the_root_are_findings() {
    let fix = "Give `pins` a list of paths from the repository's root, with `/` between their names, and `[]` when no committed file pins the surface alone.";
    let head = "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\n";

    assert_eq!(
        faults(&format!("{head}pins = \"a/b.json\"\n")),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:4: A surface states `pins` that are not a list. — fix: {fix}"
        )]
    );
    let listed = faults(&format!(
        "{head}pins = [\n  \"a/b.json\",\n  \"/a/b.json\",\n  \"a/../b.json\",\n  \"a\\\\b.json\",\n  \"\",\n  7,\n]\n"
    ));
    let expected: Vec<String> = (6..=10)
        .map(|line| {
            format!(
                "[surfaces] tools/xtask/surfaces.toml:{line}: A surface states a pin that is not a path from the repository's root. — fix: {fix}"
            )
        })
        .collect();
    assert_eq!(listed, expected);
}

/// A surface with two rows is a finding at the second.
///
/// Scenario: a table whose rows at lines 1 and 6 both name `output.v1`.
///
/// Expected behavior:
/// - one finding at line 6, which names the surface.
#[test]
fn a_surface_with_two_rows_is_a_finding_at_the_second() {
    let row = "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\npins = []\n\n";

    assert_eq!(
        faults(&format!("{row}{row}")),
        [
            "[surfaces] tools/xtask/surfaces.toml:6: The table holds the surface `output.v1` twice. — fix: Remove one of the two rows; a surface has one row, with every file that pins it."
        ]
    );
}

/// A table that cannot be read is one finding at its first line.
///
/// Scenario: the finding for a table that is missing is asked for.
///
/// Expected behavior:
/// - it is a `[surfaces]` finding at line 1 of the table's path, which says
///   to restore the file and names the page that lists the surfaces.
#[test]
fn a_table_that_cannot_be_read_is_one_finding_at_its_first_line() {
    assert_eq!(
        unread(PATH).to_string(),
        "[surfaces] tools/xtask/surfaces.toml:1: The table of surfaces, `tools/xtask/surfaces.toml`, is missing or is not UTF-8 text. — fix: Restore `tools/xtask/surfaces.toml`, which holds one row for each surface that `docs/versioning.md` lists."
    );
}

/// A pin names the paths that hold its names, and `*` stands for any
/// characters of one name.
///
/// Scenario: a pin with no `*`, and pins with `*` at the end of a name, at
/// its start, in its middle, alone and twice, are each held against paths
/// that they name and paths that they do not.
///
/// Expected behavior:
/// - a pin with no `*` names its own path, and no path that is longer,
///   shorter or spelt otherwise;
/// - `*` stands for any characters of one name, none among them, and never
///   for a `/`;
/// - what stands before a `*` and after it must both be there, and must not
///   share a character.
#[test]
fn a_pin_names_the_paths_that_hold_its_names_and_a_star_stands_for_any_characters_of_one() {
    let named = [
        ("a/b.json", "a/b.json"),
        ("a/*.json", "a/b.json"),
        ("a/*.json", "a/.json"),
        ("a/*", "a/b.json"),
        ("a/b.*", "a/b.json"),
        ("a/b*n", "a/b.json"),
        ("*/b.json", "a/b.json"),
        ("a/*.v*.json", "a/output.v1.json"),
        ("a/*b*b", "a/bb"),
        ("a/**", "a/b"),
    ];
    for (pin, path) in named {
        assert!(matches(pin, path), "`{pin}` names `{path}`");
    }
    let not_named = [
        ("a/b.json", "a/c.json"),
        ("a/b.json", "a/b.json5"),
        ("ab/c.json", "abc/c.json"),
        ("a/b.json", "a/b.json/c"),
        ("a/b.json", "a"),
        ("a/b.json", "x/a/b.json"),
        ("a/*.json", "a/b/c.json"),
        ("a/*.json", "a/b.txt"),
        ("a/*.json", "a/json"),
        ("a/*", "a/b/c"),
        ("a/*", "a"),
        ("a/b*", "a/c"),
        ("a/x*x", "a/x"),
        ("a/*b*b", "a/b"),
        ("a/*.v*.json", "a/output.json"),
        ("a/*.v*.json", "a/output.v1.txt"),
    ];
    for (pin, path) in not_named {
        assert!(!matches(pin, path), "`{pin}` does not name `{path}`");
    }
}

/// A surface is pinned by a path that any of its pins names.
///
/// Scenario: a surface with a pin of one file and a pin of a folder's JSON
/// files is asked about the file, a JSON file of the folder, a text file of
/// the folder, and a file elsewhere; and a surface with no pin about the
/// first of them.
///
/// Expected behavior:
/// - the file and the folder's JSON file pin the surface;
/// - the folder's text file and the file elsewhere do not;
/// - nothing pins a surface that has no pin.
#[test]
fn a_surface_is_pinned_by_a_path_that_any_of_its_pins_names() {
    let table = read(PATH, WHOLE).expect("the table reads");
    let (output, unpinned) = (&table.rows[0], &table.rows[1]);

    assert!(output.pinned_by("crates/formats/schemas/output.v1.json"));
    assert!(output.pinned_by("crates/faces/cli/tests/it/goldens/json/tree.json"));
    assert!(!output.pinned_by("crates/faces/cli/tests/it/goldens/human/tree.txt"));
    assert!(!output.pinned_by("crates/formats/registry.v1.json"));
    assert!(!unpinned.pinned_by("crates/formats/schemas/output.v1.json"));
}
