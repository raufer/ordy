// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a row of the table holds, and each fault of the table with its
//! finding.

use super::given::{FILES, PATH, WHOLE, faults};
use crate::changelog::surfaces::{Pattern, Surface, Table, Tier, read, unread};

/// A table states the name, the tier and the files of both its rows, in the
/// order of the file.
///
/// Scenario: a table of two rows is read: the first stable, at line 2, with
/// two files at lines 6 and 7; the second in preview, at line 10, with one
/// file at line 13.
///
/// Expected behavior:
/// - the table reads, and holds its own path and those two rows, each with
///   its line and the line of each of its files;
/// - the names are `output.v1` and `registry.v2`, in that order.
#[test]
fn a_table_states_the_name_the_tier_and_the_files_of_both_its_rows() {
    let table = read(PATH, WHOLE).expect("the table reads");

    assert_eq!(
        table,
        Table {
            path: PATH.to_owned(),
            rows: vec![
                Surface {
                    name: "output.v1".to_owned(),
                    tier: Tier::Stable,
                    files: vec![
                        Pattern {
                            path: "crates/formats/schemas/output.v1.json".to_owned(),
                            line: 6,
                        },
                        Pattern {
                            path: "crates/faces/cli/tests/it/goldens/json/*.json".to_owned(),
                            line: 7,
                        },
                    ],
                    line: 2,
                },
                Surface {
                    name: "registry.v2".to_owned(),
                    tier: Tier::Preview,
                    files: vec![Pattern {
                        path: "crates/formats/registry.v2.json".to_owned(),
                        line: 13,
                    }],
                    line: 10,
                },
            ],
        }
    );
    assert_eq!(table.names(), ["output.v1", "registry.v2"]);
}

/// A table with no row reads, and holds no surface.
///
/// Scenario: an empty text, and a text of one comment, are each read.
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
/// - there is one finding;
/// - it is a `[surfaces]` finding at line 3, which says that the table is
///   not TOML that can be read;
/// - its fix says to correct the TOML at that line.
#[test]
fn a_table_that_is_not_toml_is_one_finding_at_the_faulty_line() {
    let found = faults("[[surface]]\ntier = \"stable\"\nname = \"output.v1\nfiles = []\n");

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

/// A key at the top that is not the list of surfaces is a finding.
///
/// Scenario: three tables are read: one with a key `surfaces` at its top, one
/// whose `surface` is a text, and one whose `surface` is a list of a number.
///
/// Expected behavior:
/// - the first is one finding at line 1, which names the key `surfaces`;
/// - the second is one finding at line 1, which names the key `surface`;
/// - the third is one finding at line 1, which says that a row of `surface`
///   is not a table;
/// - each fix says how a row is written.
#[test]
fn a_key_at_the_top_that_is_not_the_list_of_surfaces_is_a_finding() {
    let written = "Write each surface as `[[surface]]` with its `name`, its `tier`, `stable` or `preview`, and its `files`, a list of paths from the repository's root.";

    assert_eq!(
        faults("surfaces = []\n"),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:1: The table of surfaces has no key `surfaces` of this form. — fix: {written}"
        )]
    );
    assert_eq!(
        faults("surface = \"output.v1\"\n"),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:1: The table of surfaces has no key `surface` of this form. — fix: {written}"
        )]
    );
    assert_eq!(
        faults("surface = [1]\n"),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:1: A row of `surface` is not a table. — fix: {written}"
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
        faults(
            "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/b.json\"]\nglobs = []\n"
        ),
        [
            "[surfaces] tools/xtask/surfaces.toml:5: A surface has no key `globs`. — fix: Remove it, or spell it as one of `name`, `tier` and `files`."
        ]
    );
}

/// A row that lacks one of its three keys is a finding at the row.
///
/// Scenario: three tables are read, each of one row at line 2 that lacks one
/// key: its `name`, its `tier`, its `files`.
///
/// Expected behavior:
/// - the first is one finding at line 2, which names `name` and says what to
///   give it;
/// - the second is one finding at line 2, which names `tier` and its two
///   values;
/// - the third is one finding at line 2, which names `files` and says what
///   they hold.
#[test]
fn a_row_that_lacks_one_of_its_three_keys_is_a_finding_at_the_row() {
    assert_eq!(
        faults("# A table.\n[[surface]]\ntier = \"stable\"\nfiles = [\"a/b.json\"]\n"),
        [
            "[surfaces] tools/xtask/surfaces.toml:2: A surface states no `name`. — fix: Give `name` the surface's name as `docs/versioning.md` lists it, as a text of one line."
        ]
    );
    assert_eq!(
        faults("# A table.\n[[surface]]\nname = \"output.v1\"\nfiles = [\"a/b.json\"]\n"),
        [
            "[surfaces] tools/xtask/surfaces.toml:2: A surface states no `tier`. — fix: Give `tier` one of `stable` and `preview`, as a text."
        ]
    );
    assert_eq!(
        faults("# A table.\n[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\n"),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:2: A surface states no `files`. — fix: {FILES}"
        )]
    );
}

/// A name that is not a text of one line is a finding at the key.
///
/// Scenario: five rows are read, whose `name`, at line 2, is an empty text,
/// a text of spaces, a text with a line feed, a text with a carriage return,
/// and a number.
///
/// Expected behavior:
/// - each is one finding at line 2, which says that the name is not a text
///   of one line.
#[test]
fn a_name_that_is_not_a_text_of_one_line_is_a_finding_at_the_key() {
    for name in ["\"\"", "\"  \"", "\"output\\nv1\"", "\"output\\rv1\"", "1"] {
        assert_eq!(
            faults(&format!(
                "[[surface]]\nname = {name}\ntier = \"stable\"\nfiles = [\"a/b.json\"]\n"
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
/// Scenario: rows whose `tier`, at line 3, is `internal`, `Stable` and a
/// boolean are each read; then a row for each of the two tiers.
///
/// Expected behavior:
/// - each of the first three is one finding at line 3, which names the two
///   tiers;
/// - `stable` reads as the stable tier, and `preview` as the tier in
///   preview.
#[test]
fn a_tier_that_is_neither_of_the_two_is_a_finding_at_the_key() {
    let row = |tier: &str| {
        format!("[[surface]]\nname = \"output.v1\"\ntier = {tier}\nfiles = [\"a/b.json\"]\n")
    };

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

/// Files that are not a list of one path at least are a finding at the key.
///
/// Scenario: two rows are read: one whose `files`, at line 4, is a text, and
/// one whose `files` is an empty list.
///
/// Expected behavior:
/// - the first is one finding at line 4, which says that the files are not a
///   list;
/// - the second is one finding at line 4, which says that the files hold no
///   path.
#[test]
fn files_that_are_not_a_list_of_one_path_at_least_are_a_finding_at_the_key() {
    let head = "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\n";

    assert_eq!(
        faults(&format!("{head}files = \"a/b.json\"\n")),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:4: A surface states `files` that are not a list. — fix: {FILES}"
        )]
    );
    assert_eq!(
        faults(&format!("{head}files = []\n")),
        [format!(
            "[surfaces] tools/xtask/surfaces.toml:4: A surface states `files` that hold no path. — fix: {FILES}"
        )]
    );
}

/// A file that is not a path from the root, in a folder written out, is a
/// finding at its own line.
///
/// Scenario: a row whose list holds, one a line from line 5: a path; a path
/// from the system's root; a path that climbs out; a path with a backslash;
/// an empty text; a number; a name in no folder; a path with `*` in a
/// folder; a path with `?`; and a path with `[`.
///
/// Expected behavior:
/// - there are nine findings, one for each faulty value, at lines 6 to 14,
///   and none for the path at line 5;
/// - each says that the file is not a path from the root in a folder that is
///   written out.
#[test]
fn a_file_that_is_not_a_path_from_the_root_in_a_folder_written_out_is_a_finding() {
    let listed = faults(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\n  \"a/b.json\",\n  \"/a/b.json\",\n  \"a/../b.json\",\n  \"a\\\\b.json\",\n  \"\",\n  7,\n  \"b.json\",\n  \"a/*/b.json\",\n  \"a/b?.json\",\n  \"a/[b].json\",\n]\n",
    );

    let expected: Vec<String> = (6..=14)
        .map(|line| {
            format!(
                "[surfaces] tools/xtask/surfaces.toml:{line}: A surface states a file that is not a path from the repository's root, in a folder that is written out. — fix: {FILES}"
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
    let row = "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/b.json\"]\n\n";

    assert_eq!(
        faults(&format!("{row}{row}")),
        [
            "[surfaces] tools/xtask/surfaces.toml:6: The table holds the surface `output.v1` twice. — fix: Remove one of the two rows; a surface has one row, with every file that states it."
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
