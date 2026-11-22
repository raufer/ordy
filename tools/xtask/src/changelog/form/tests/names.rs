// SPDX-License-Identifier: MIT OR Apache-2.0
//! The surfaces that a change's file names, held to the table: a name that
//! the table does not hold, and the one case where it may be named.

use super::given::{PATH, assert_planted};
use crate::changelog::form::{Left, held, read};
use crate::changelog::surfaces::{self, Table};

/// The table of surfaces that the files are held to: two rows.
fn table() -> Table {
    surfaces::read(
        "tools/xtask/surfaces.toml",
        "[[surface]]\nname = \"importa describe\"\ntier = \"stable\"\nfiles = [\"a/*.json\"]\n\n[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"b/output.v1.json\"]\n",
    )
    .expect("the table reads")
}

/// Returns the findings on the names of the file `text`, held to `table`
/// with what `left` knows, each as the line that `verify` prints.
fn unheld(text: &str, table: &Table, left: Left<'_>) -> Vec<String> {
    held(PATH, &read(PATH, text), table, left)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A surface that the table does not hold is a finding at the name, which
/// gives the nearest row.
///
/// Scenario: a file whose list holds a row of the table at line 5 and
/// `output.v2` at line 6 is held to the table of two rows; a file that names
/// `output.v1` is held to a table with no row; and a file that names a row
/// alone is held to the table of two rows.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - the first is one finding at line 6, which names `output.v2`, the table,
///   and `output.v1` as the nearest surface;
/// - the second is one finding at line 4, which says that the table holds
///   no row and where a row is added;
/// - the third has no finding.
#[test]
fn a_surface_that_the_table_does_not_hold_is_a_finding_that_gives_the_nearest_row() {
    let listed = "[\"importa describe\"]";

    assert_eq!(
        unheld(
            &assert_planted(listed, "[\n  \"importa describe\",\n  \"output.v2\",\n]"),
            &table(),
            Left::Unknown
        ),
        [
            "[CHANGE-001] changes/describe-command.toml:6: `surfaces` names `output.v2`, which is no surface of `tools/xtask/surfaces.toml`. — fix: Name the surface as the table spells it; the nearest is `output.v1`."
        ]
    );
    let empty = surfaces::read("tools/xtask/surfaces.toml", "").expect("the table reads");
    assert_eq!(
        unheld(
            &assert_planted(listed, "[\"output.v1\"]"),
            &empty,
            Left::Unknown
        ),
        [
            "[CHANGE-001] changes/describe-command.toml:4: `surfaces` names `output.v1`, which is no surface of `tools/xtask/surfaces.toml`. — fix: Add the surface's row to `tools/xtask/surfaces.toml` and to the table of `docs/versioning.md`; the table holds no row."
        ]
    );
    assert_eq!(
        unheld(&assert_planted("added", "added"), &table(), Left::Unknown),
        [""; 0]
    );
}

/// A file of the kind `removed` may name a surface that left the table, and
/// no other file may.
///
/// Scenario: a file that names `registry.v1`, which the table of two rows
/// does not hold, is held four ways: of the kind `removed`, where the
/// surface is known to have left the table; of the kind `removed`, where
/// another surface alone is known to have left; of the kind `removed`,
/// where nothing is known of what left; and of the kind `changed`, where
/// the surface is known to have left.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - the first has no finding: the name is one that left the table;
/// - the second is one finding at line 4, for `registry.v1`: it is neither
///   a row nor a surface that left;
/// - the third has no finding: the file is not held again;
/// - the fourth is one finding at line 4: only a removal may name it.
#[test]
fn a_file_of_the_kind_removed_may_name_a_surface_that_left_the_table() {
    let finding = "[CHANGE-001] changes/describe-command.toml:4: `surfaces` names `registry.v1`, which is no surface of `tools/xtask/surfaces.toml`. — fix: Name the surface as the table spells it; the nearest is `output.v1`.";
    let naming = |kind: &str| {
        assert_planted("\"added\"", &format!("\"{kind}\""))
            .replace("importa describe", "registry.v1")
    };
    let registry = ["registry.v1".to_owned()];
    let other = ["description.v1".to_owned()];

    assert_eq!(
        unheld(&naming("removed"), &table(), Left::Known(&registry)),
        [""; 0]
    );
    assert_eq!(
        unheld(&naming("removed"), &table(), Left::Known(&other)),
        [finding]
    );
    assert_eq!(unheld(&naming("removed"), &table(), Left::Unknown), [""; 0]);
    assert_eq!(
        unheld(&naming("changed"), &table(), Left::Known(&registry)),
        [finding]
    );
}
