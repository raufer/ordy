// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change that moves a surface's pin owes: a finding for each surface
//! that no file it brings names.

use super::findings;
use crate::changed::Changed;
use crate::changelog::surfaces::{self, Table};

/// The table of surfaces: one pinned by a schema, one by a folder's JSON
/// goldens, one by nothing.
fn table() -> Table {
    surfaces::read(
        "tools/xtask/surfaces.toml",
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\npins = [\"crates/formats/schemas/output.v1.json\"]\n\n[[surface]]\nname = \"importa describe\"\ntier = \"stable\"\npins = [\"crates/faces/cli/tests/it/goldens/json/*.json\"]\n\n[[surface]]\nname = \"exit-classes\"\ntier = \"stable\"\npins = []\n",
    )
    .expect("the table reads")
}

/// Returns a path that a change adds or alters.
fn kept(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        deleted: false,
    }
}

/// Returns a path that a change removes.
fn removed(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        deleted: true,
    }
}

/// Returns the findings of a change, each as the line that `verify` prints.
fn owed(paths: &[Changed], brought: &[&str]) -> Vec<String> {
    let brought: Vec<String> = brought.iter().map(|name| (*name).to_owned()).collect();
    findings("main", paths, &table(), &brought)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// What the fix of a finding says, for the surface `name`.
fn fix(name: &str) -> String {
    format!(
        "Add a file to `changes/`, named for the change in lower-case words joined by `-` and ended with `.toml`, with the licence line first and then `kind`, `breaks`, `surfaces = [\"{name}\"]` and `text`; `docs/versioning.md` gives the form."
    )
}

/// A change that moves a pin and brings no file is a finding at the pin.
///
/// Scenario: a change alters the schema that pins `output.v1`, and brings no
/// file.
///
/// Expected behavior:
/// - one `CHANGE-002` finding at line 1 of the schema, which names the base,
///   the surface, and the file to add with the surface in its `surfaces`.
#[test]
fn a_change_that_moves_a_pin_and_brings_no_file_is_a_finding_at_the_pin() {
    assert_eq!(
        owed(&[kept("crates/formats/schemas/output.v1.json")], &[]),
        [format!(
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1: The change against `main` adds or alters this file, which pins the surface `output.v1`, and brings no file under `changes/` that names that surface. — fix: {}",
            fix("output.v1")
        )]
    );
}

/// A change that brings a file which names the surface owes nothing.
///
/// Scenario: a change alters the schema that pins `output.v1` and a golden
/// that pins `importa describe`; it brings files that name both surfaces,
/// then one that names the first alone, then one that names a surface whose
/// pins it did not move.
///
/// Expected behavior:
/// - with both named, no finding;
/// - with `output.v1` alone named, one finding, for `importa describe`, at
///   the golden;
/// - with `exit-classes` alone named, a finding for each of the two
///   surfaces, in the order of the table.
#[test]
fn a_change_that_brings_a_file_which_names_the_surface_owes_nothing() {
    let paths = [
        kept("crates/faces/cli/tests/it/goldens/json/tree.json"),
        kept("crates/formats/schemas/output.v1.json"),
    ];
    let golden = format!(
        "[CHANGE-002] crates/faces/cli/tests/it/goldens/json/tree.json:1: The change against `main` adds or alters this file, which pins the surface `importa describe`, and brings no file under `changes/` that names that surface. — fix: {}",
        fix("importa describe")
    );

    assert_eq!(owed(&paths, &["importa describe", "output.v1"]), [""; 0]);
    assert_eq!(owed(&paths, &["output.v1"]), [golden.as_str()]);
    assert_eq!(
        owed(&paths, &["exit-classes"]),
        [
            format!(
                "[CHANGE-002] crates/formats/schemas/output.v1.json:1: The change against `main` adds or alters this file, which pins the surface `output.v1`, and brings no file under `changes/` that names that surface. — fix: {}",
                fix("output.v1")
            ),
            golden,
        ]
    );
}

/// A surface whose pins a change moves is one finding, at the first of them.
///
/// Scenario: a change alters three goldens of the JSON output, given out of
/// order, and removes none.
///
/// Expected behavior:
/// - one finding, at the golden whose path comes first, `bare.json`.
#[test]
fn a_surface_whose_pins_a_change_moves_is_one_finding_at_the_first_of_them() {
    let found = owed(
        &[
            kept("crates/faces/cli/tests/it/goldens/json/tree.json"),
            kept("crates/faces/cli/tests/it/goldens/json/bare.json"),
            kept("crates/faces/cli/tests/it/goldens/json/leaf.json"),
        ],
        &[],
    );

    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("[CHANGE-002] crates/faces/cli/tests/it/goldens/json/bare.json:1: "),
        "{found:?}"
    );
}

/// A pin that a change removes is moved, and the finding says that it was
/// removed.
///
/// Scenario: a change removes the schema that pins `output.v1`, and brings
/// no file.
///
/// Expected behavior:
/// - one finding at the schema, which says that the change removes the file.
#[test]
fn a_pin_that_a_change_removes_is_moved_and_the_finding_says_so() {
    assert_eq!(
        owed(&[removed("crates/formats/schemas/output.v1.json")], &[]),
        [format!(
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1: The change against `main` removes this file, which pins the surface `output.v1`, and brings no file under `changes/` that names that surface. — fix: {}",
            fix("output.v1")
        )]
    );
}

/// A change that moves no pin owes nothing.
///
/// Scenario: a change alters a golden of the rendering for a person, a
/// source file of the crate that holds the schemas, the table of surfaces
/// and a file of `changes/`, and brings no file that names a surface; and a
/// change of no path.
///
/// Expected behavior:
/// - neither has a finding: no path of either is a pin.
#[test]
fn a_change_that_moves_no_pin_owes_nothing() {
    let paths = [
        kept("crates/faces/cli/tests/it/goldens/human/tree.txt"),
        kept("crates/formats/src/output/schema.rs"),
        kept("tools/xtask/surfaces.toml"),
        removed("changes/describe-command.toml"),
    ];

    assert_eq!(owed(&paths, &[]), [""; 0]);
    assert_eq!(owed(&[], &[]), [""; 0]);
}
