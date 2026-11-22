// SPDX-License-Identifier: MIT OR Apache-2.0
//! The findings of the tree's rows: a surface's file altered or removed, a
//! row's `files` altered, and a row added, each with nothing that answers.

use std::collections::BTreeSet;

use super::given::{SCHEMA, TREE, fix, holding, kept, owed, read, removed, said, table};
use crate::changelog::base::Base;
use crate::changelog::owed::{Files, findings};
use crate::changelog::surfaces::Surface;

/// A surface's file altered or removed with no file that names the surface
/// is a finding at the file.
///
/// Scenario: the base holds the schema that states `output.v1`. The change
/// alters it and brings nothing; removes it and brings nothing; alters it
/// and brings a file that names `output.v1`; and alters it and brings a
/// file that names `importa describe` alone.
///
/// Expected behavior:
/// - altered with nothing brought: one `CHANGE-002` finding at line 1 of
///   the schema, which says that the change alters the file and names the
///   base, the surface and the file to add;
/// - removed: the same finding, which says that the change removes it;
/// - with the surface named: no finding;
/// - with another surface named: the finding of the first.
#[test]
fn a_surface_s_file_altered_or_removed_with_no_file_that_names_it_is_a_finding_at_the_file() {
    let was = holding(&[SCHEMA]);
    let altered = format!(
        "[CHANGE-002] crates/formats/schemas/output.v1.json:1: The change against `main` alters this file, which states the surface `output.v1`, and no file under `changes/` that it adds, or whose words it alters, names that surface. — fix: {}",
        fix("output.v1", "`kind`")
    );

    assert_eq!(
        owed(&[kept(SCHEMA)], &table(), &was, &[]),
        [altered.as_str()]
    );
    assert_eq!(
        owed(&[removed(SCHEMA)], &table(), &was, &[]),
        [format!(
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1: The change against `main` removes this file, which states the surface `output.v1`, and no file under `changes/` that it adds, or whose words it alters, names that surface. — fix: {}",
            fix("output.v1", "`kind`")
        )]
    );
    assert_eq!(
        owed(
            &[kept(SCHEMA)],
            &table(),
            &was,
            &[said("changed", "output.v1", "The line.")]
        ),
        [""; 0]
    );
    assert_eq!(
        owed(
            &[kept(SCHEMA)],
            &table(),
            &was,
            &[said("changed", "importa describe", "The tree.")]
        ),
        [altered.as_str()]
    );
}

/// A file that a change adds under a path of a row that stands owes
/// nothing.
///
/// Scenario: the change adds a golden under the folder whose JSON files
/// state `importa describe`: the base does not hold it. It brings no file.
///
/// Expected behavior:
/// - no finding: nothing that was stated changed.
#[test]
fn a_file_that_a_change_adds_under_a_path_of_a_row_that_stands_owes_nothing() {
    let added = "crates/faces/cli/tests/it/goldens/json/two-words.json";

    assert_eq!(
        owed(&[kept(added)], &table(), &Base::default(), &[]),
        [""; 0]
    );
}

/// A surface several of whose files a change alters is one finding, at the
/// first of them.
///
/// Scenario: the change alters three goldens of the JSON output, which the
/// base holds, given out of order, and brings no file.
///
/// Expected behavior:
/// - there is one finding;
/// - it is at the golden whose path comes first, `bare.json`.
#[test]
fn a_surface_several_of_whose_files_a_change_alters_is_one_finding_at_the_first() {
    let (bare, leaf) = (
        "crates/faces/cli/tests/it/goldens/json/bare.json",
        "crates/faces/cli/tests/it/goldens/json/leaf.json",
    );

    let found = owed(
        &[kept(TREE), kept(bare), kept(leaf)],
        &table(),
        &holding(&[TREE, bare, leaf]),
        &[],
    );

    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("[CHANGE-002] crates/faces/cli/tests/it/goldens/json/bare.json:1: "),
        "{found:?}"
    );
}

/// A row that a change adds owes a file of the kind `added` that names it,
/// and nothing for its own files.
///
/// Scenario: the base's table holds `output.v1` alone, and the tree's also
/// holds `importa describe`, at line 6; the change alters a golden of that
/// surface, which the base holds. It brings nothing; a file of the kind
/// `changed` that names the surface; and a file of the kind `added` that
/// names it.
///
/// Expected behavior:
/// - with nothing brought: one finding, at line 6 of the table, which says
///   that the change adds the surface and names the kind `added`; and none
///   at the golden;
/// - with a file of the kind `changed`: the same finding;
/// - with a file of the kind `added`: no finding.
#[test]
fn a_row_that_a_change_adds_owes_a_file_of_the_kind_added_that_names_it() {
    let was = Base {
        holds: BTreeSet::from([TREE.to_owned()]),
        rows: Some(table().rows.into_iter().take(1).collect::<Vec<Surface>>()),
        ..Base::default()
    };
    let finding = format!(
        "[CHANGE-002] tools/xtask/surfaces.toml:6: The change against `main` adds the surface `importa describe` to the table, and no file under `changes/` that it adds, or whose words it alters, is of the kind `added` and names that surface. — fix: {}",
        fix("importa describe", "`kind = \"added\"`")
    );

    assert_eq!(owed(&[kept(TREE)], &table(), &was, &[]), [finding.as_str()]);
    assert_eq!(
        owed(
            &[kept(TREE)],
            &table(),
            &was,
            &[said("changed", "importa describe", "The tree.")]
        ),
        [finding.as_str()]
    );
    assert_eq!(
        owed(
            &[kept(TREE)],
            &table(),
            &was,
            &[said("added", "importa describe", "The tree.")]
        ),
        [""; 0]
    );
}

/// A change that touches no surface's file and not the table owes nothing.
///
/// Scenario: the change alters a golden of the rendering for a person, a
/// source file of the crate that holds the schemas and a file of
/// `changes/`, all of which the base holds, and brings no file; and a
/// change of no path.
///
/// Expected behavior:
/// - neither has a finding.
#[test]
fn a_change_that_touches_no_surface_s_file_and_not_the_table_owes_nothing() {
    let paths = [
        kept("changes/waiting.toml"),
        kept("crates/faces/cli/tests/it/goldens/human/tree.txt"),
        kept("crates/formats/src/output/schema.rs"),
    ];
    let was = holding(&[
        "changes/waiting.toml",
        "crates/faces/cli/tests/it/goldens/human/tree.txt",
        "crates/formats/src/output/schema.rs",
    ]);

    assert_eq!(owed(&paths, &table(), &was, &[]), [""; 0]);
    assert_eq!(owed(&[], &table(), &Base::default(), &[]), [""; 0]);
}

/// A row that stands and whose `files` a change alters owes a file that
/// names its surface.
///
/// Scenario: at the base the row `output.v1` names its schema alone; in the
/// tree it names that schema and a second one, which the change adds. The
/// change brings nothing; then a file that names `output.v1`; then nothing,
/// where the row names the same two files at the base, in the other order.
///
/// Expected behavior:
/// - with nothing brought: one `CHANGE-002` finding at line 1 of the table,
///   the row's line, which says that the change alters the `files` of the
///   surface;
/// - with the surface named: no finding;
/// - with the same files in another order at the base: no finding.
#[test]
fn a_row_that_stands_and_whose_files_a_change_alters_owes_a_file_that_names_its_surface() {
    let second = "crates/formats/schemas/output.v2.json";
    let now = read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\", \"crates/formats/schemas/output.v2.json\"]\n",
    );
    let one = Base {
        rows: Some(table().rows.into_iter().take(1).collect::<Vec<Surface>>()),
        ..Base::default()
    };
    let reordered = Base {
        rows: Some(
            read(
                "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v2.json\", \"crates/formats/schemas/output.v1.json\"]\n",
            )
            .rows,
        ),
        ..Base::default()
    };

    assert_eq!(
        owed(&[kept(second)], &now, &one, &[]),
        [format!(
            "[CHANGE-002] tools/xtask/surfaces.toml:1: The change against `main` alters the `files` of the surface `output.v1` in the table, and no file under `changes/` that it adds, or whose words it alters, names that surface. — fix: {}",
            fix("output.v1", "`kind`")
        )]
    );
    assert_eq!(
        owed(
            &[kept(second)],
            &now,
            &one,
            &[said("changed", "output.v1", "The line.")]
        ),
        [""; 0]
    );
    assert_eq!(owed(&[], &now, &reordered, &[]), [""; 0]);
}

/// A file that the base's row named, and that a change removes while it
/// points the row elsewhere, owes a file for that surface.
///
/// Scenario: at the base the row `output.v1` names `output.v1.json`; in the
/// tree it names `output.v1.schema.json`. The change removes the first file
/// and adds the second. It brings nothing; then a file that names
/// `output.v1`.
///
/// Expected behavior:
/// - with nothing brought: one `CHANGE-002` finding at line 1 of the file
///   removed, which says that the change removes it and names the surface;
/// - with the surface named: no finding.
#[test]
fn a_file_that_the_base_s_row_named_and_a_change_removes_owes_a_file_for_that_surface() {
    let now = read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.schema.json\"]\n",
    );
    let was = Base {
        rows: Some(table().rows.into_iter().take(1).collect::<Vec<Surface>>()),
        ..Base::default()
    };
    let paths = [
        removed(SCHEMA),
        kept("crates/formats/schemas/output.v1.schema.json"),
    ];

    assert_eq!(
        owed(&paths, &now, &was, &[]),
        [format!(
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1: The change against `main` removes this file, which states the surface `output.v1`, and no file under `changes/` that it adds, or whose words it alters, names that surface. — fix: {}",
            fix("output.v1", "`kind`")
        )]
    );
    assert_eq!(
        owed(
            &paths,
            &now,
            &was,
            &[said("changed", "output.v1", "The schema moved.")]
        ),
        [""; 0]
    );
}

/// A file added that the base's wider row would have named is not said to
/// be altered: the finding is the row's.
///
/// Scenario: at the base the row `output.v1` names every JSON file of the
/// schemas' folder; in the tree it names its one schema. The change adds a
/// third schema there, which the base does not hold, and brings nothing.
///
/// Expected behavior:
/// - one `CHANGE-002` finding, at line 1 of the table, for the `files` of
///   the row;
/// - none at the added file.
#[test]
fn a_file_added_that_the_base_s_wider_row_would_have_named_is_not_said_to_be_altered() {
    let was = Base {
        rows: Some(
            read(
                "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/*.json\"]\n",
            )
            .rows,
        ),
        ..Base::default()
    };
    let now = read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n",
    );

    let found: Vec<String> = findings(
        "main",
        &[kept("crates/formats/schemas/output.v3.json")],
        &now,
        &was,
        &Files::default(),
    )
    .iter()
    .map(|finding| format!("{}:{}", finding.path, finding.line))
    .collect();

    assert_eq!(found, ["tools/xtask/surfaces.toml:1"]);
}
