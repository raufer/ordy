// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of surfaces held to a listing of the tree: a file of a
//! surface's kind that no row names, a file that lost its row, and a path
//! of a row that names nothing.

use super::{naming_nothing, unnamed};
use crate::changelog::surfaces::{self, Table};

/// Reads a table of surfaces from its text.
fn read(text: &str) -> Table {
    surfaces::read("tools/xtask/surfaces.toml", text).expect("the table reads")
}

/// A table of one row, `output.v1`, stated by one schema, at line 4.
fn table() -> Table {
    read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n",
    )
}

/// Returns the paths given, as a listing of the tree holds them.
fn listed(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

/// A file of a surface's kind that no row names is a finding at the file,
/// with the row to add.
///
/// Scenario: the tree holds, under the folder of the schema that states
/// `output.v1`, that schema and a second one, `output.v2.json`, which no row
/// names; the base's table is the tree's.
///
/// Expected behavior:
/// - one `[surfaces]` finding, at line 1 of the second schema, which names
///   the table and the surface whose files it lies with, and gives the two
///   ways to name it: a row of its own, or the row of that surface;
/// - no finding for the schema that the row names.
#[test]
fn a_file_of_a_surface_s_kind_that_no_row_names_is_a_finding_at_the_file() {
    let tree = listed(&[
        "crates/formats/schemas/output.v1.json",
        "crates/formats/schemas/output.v2.json",
    ]);

    let found: Vec<String> = unnamed(&table(), &[], &tree)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[surfaces] crates/formats/schemas/output.v2.json:1: No row of `tools/xtask/surfaces.toml` names this file, which lies with the files of the surface `output.v1`. — fix: Give the file a row of its own, with its `name`, its `tier` and `files = [\"crates/formats/schemas/output.v2.json\"]`, which owes a file of the kind `added` under `changes/`; or, where it states the surface `output.v1`, add the path to the `files` of that row, which then owes a file that names the surface."
        ]
    );
}

/// A file that a row named at the base, and that no row names now, is a
/// finding that says which surface named it.
///
/// Scenario: the base's table held `output.v1`, stated by its schema, and
/// the tree's table holds `description.v1` alone, stated by another schema
/// of the same folder; the tree holds both schemas.
///
/// Expected behavior:
/// - one `[surfaces]` finding, at line 1 of the schema of `output.v1`, which
///   says that the surface named it at the base and that no row names it
///   now;
/// - no finding for the schema that a row names.
#[test]
fn a_file_that_a_row_named_at_the_base_and_no_row_names_now_is_a_finding() {
    let now = read(
        "[[surface]]\nname = \"description.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/description.v1.json\"]\n",
    );
    let tree = listed(&[
        "crates/formats/schemas/description.v1.json",
        "crates/formats/schemas/output.v1.json",
    ]);

    let found: Vec<String> = unnamed(&now, &table().rows, &tree)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[surfaces] crates/formats/schemas/output.v1.json:1: The surface `output.v1` named this file at the base of the change, and no row of `tools/xtask/surfaces.toml` names it now. — fix: Name the file in the `files` of a row of `tools/xtask/surfaces.toml`, or remove it in the change that removes its surface."
        ]
    );
}

/// A file that lies with no row's files, and that no row named, is no
/// finding.
///
/// Scenario: the listing holds the schema that the row names, a JSON file
/// in a folder that no path of the table names, a JSON file in a folder
/// under the schema's, and a Markdown file in the schema's own folder; the
/// base's table is the tree's.
///
/// Expected behavior:
/// - no finding: the census holds the folders that the table names, and
///   directly in them the files that end as a surface's files end.
#[test]
fn a_file_that_lies_with_no_row_s_files_is_no_finding() {
    let tree = listed(&[
        "crates/formats/schemas/notes.md",
        "crates/formats/schemas/output.v1.json",
        "crates/formats/schemas/v2/output.json",
        "crates/other/data.json",
    ]);

    assert_eq!(unnamed(&table(), &[], &tree), Vec::new());
}

/// A path of a row that names no file of the tree is a finding at its line.
///
/// Scenario: a table whose one row states two paths, the first at line 5
/// and the second, with a `*`, at line 6; the tree holds the first path's
/// file and no file that the second names. Then the tree holds one file
/// that the second names too.
///
/// Expected behavior:
/// - first, one `[surfaces]` finding at line 6 of the table, which names the
///   surface and the path;
/// - then, no finding.
#[test]
fn a_path_of_a_row_that_names_no_file_of_the_tree_is_a_finding_at_its_line() {
    let two = read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\n  \"crates/formats/schemas/output.v1.json\",\n  \"crates/formats/goldens/*.json\",\n]\n",
    );

    let found: Vec<String> =
        naming_nothing(&two, &listed(&["crates/formats/schemas/output.v1.json"]))
            .iter()
            .map(ToString::to_string)
            .collect();

    assert_eq!(
        found,
        [
            "[surfaces] tools/xtask/surfaces.toml:6: The surface `output.v1` names `crates/formats/goldens/*.json`, and the tree holds no such file. — fix: Correct the path, or remove it from `files`; a row names only files that the tree holds."
        ]
    );
    assert_eq!(
        naming_nothing(
            &two,
            &listed(&[
                "crates/formats/goldens/tree.json",
                "crates/formats/schemas/output.v1.json",
            ]),
        ),
        Vec::new()
    );
}

/// A file beside a file of a surface in preview is no finding, and a file
/// that the surface in preview named at the base still is.
///
/// Scenario: a table of one row in preview, `import importa`, stated by
/// `python/src/importa/__init__.py`; the tree holds that file and
/// `version.py` beside it. First the base's table is the tree's; then the
/// base's row also named `version.py`.
///
/// Expected behavior:
/// - first, no finding: the folder of a surface in preview is not held;
/// - then, one `[surfaces]` finding at `version.py`, which says that the
///   surface named it at the base.
#[test]
fn a_file_beside_a_file_of_a_surface_in_preview_is_no_finding() {
    let preview = read(
        "[[surface]]\nname = \"import importa\"\ntier = \"preview\"\nfiles = [\"python/src/importa/__init__.py\"]\n",
    );
    let tree = listed(&[
        "python/src/importa/__init__.py",
        "python/src/importa/version.py",
    ]);

    assert_eq!(unnamed(&preview, &[], &tree), Vec::new());

    let before = read(
        "[[surface]]\nname = \"import importa\"\ntier = \"preview\"\nfiles = [\"python/src/importa/__init__.py\", \"python/src/importa/version.py\"]\n",
    );
    let found: Vec<String> = unnamed(&preview, &before.rows, &tree)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[surfaces] python/src/importa/version.py:1: The surface `import importa` named this file at the base of the change, and no row of `tools/xtask/surfaces.toml` names it now. — fix: Name the file in the `files` of a row of `tools/xtask/surfaces.toml`, or remove it in the change that removes its surface."
        ]
    );
}
