// SPDX-License-Identifier: MIT OR Apache-2.0
//! A machine built by hand, where the change touches the table of surfaces:
//! a row that leaves the table with and without its file of the kind
//! `removed`, a file of the surface that left which stays in the tree, a
//! waiting file that names a surface no table holds, a base that holds no
//! table, and a surface's file renamed with its row.

use xtask::finding::Exit;

use crate::fake::{Fake, SURFACES, exits, heads, run};

/// The licence line that a change's file opens with, written in two parts,
/// as `reuse` reads the whole tag anywhere in a file as that file's own.
const LINE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0");

/// The tree's table: one row, `output.v1`, at line 1.
const NOW: &str = "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/*.json\"]\n";

/// The base's table: the tree's row, and `records.v1` after it.
const BEFORE: &str = "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/*.json\"]\n\n[[surface]]\nname = \"records.v1\"\ntier = \"stable\"\nfiles = [\"b/*.json\"]\n";

/// Returns a machine in git whose change against `main` alters the table of
/// surfaces and adds the files of `untracked`: the tree's table holds
/// `output.v1`, stated by `a/one.json`, and the base's also held
/// `records.v1`.
fn machine(untracked: &str) -> Fake {
    Fake::clean()
        .in_git("M\0tools/xtask/surfaces.toml\0", untracked)
        .with_file(SURFACES.0, NOW)
        .with_file("/r/a/one.json", "{}\n")
        .answering(
            "git ls-tree -r -z --name-only",
            exits(0, "tools/xtask/surfaces.toml\0"),
        )
        .answering(
            "git show 0123456789ab:./tools/xtask/surfaces.toml",
            exits(0, BEFORE),
        )
}

/// Returns a change's file of the kind `removed` that names `surface`, at
/// line 4.
fn removal_of(surface: &str) -> String {
    format!(
        "{LINE}\nkind = \"removed\"\nbreaks = true\nsurfaces = [\"{surface}\"]\ntext = \"The surface is gone.\"\n"
    )
}

/// What the finding of a row removed with no file says, for `records.v1`.
const OWED: &str = "[CHANGE-002] tools/xtask/surfaces.toml:1: The change against `main` removes the surface `records.v1` from the table, and no file under `changes/` that it adds, or whose words it alters, is of the kind `removed` and names that surface. — fix: Add a file to `changes/`, named for the change in lower-case words joined by `-` and ended with `.toml`, with the licence line first and then `kind = \"removed\"`, `breaks`, `surfaces = [\"records.v1\"]` and `text`; `docs/versioning.md` gives the form.";

/// A row removed with no file of the kind `removed` is a finding at the
/// table, and with one that names the surface the change owes nothing.
///
/// Scenario: the change takes `records.v1` out of the table. It is run
/// twice: bringing no file; and adding a file of the kind `removed` that
/// names `records.v1`.
///
/// Expected behavior:
/// - with no file: one `CHANGE-002` finding at the table's first line, which
///   names the surface and the kind `removed`;
/// - with the file: the run prints nothing and exits clean, and the name of
///   the surface that left is no fault of the file's form.
#[test]
fn a_row_removed_owes_a_file_of_the_kind_removed_and_with_it_owes_nothing() {
    let bare = run("verify --fast", &machine(""));

    assert_eq!(bare.out, [OWED]);

    let answered = machine("changes/records-removed.toml\0")
        .with_file("/r/changes/records-removed.toml", &removal_of("records.v1"));

    let run = run("verify --fast", &answered);

    assert_eq!((run.exit, &run.out), (Exit::Clean, &Vec::new()));
}

/// A file of the surface that left, which the tree still holds, is a
/// finding at the file.
///
/// Scenario: the change takes `records.v1` out of the table and adds its
/// file of the kind `removed`; the tree still holds `b/two.json`, which the
/// base's row named, and no row of the tree names its folder.
///
/// Expected behavior:
/// - one `[surfaces]` finding at the file, which says that the surface
///   named it at the base and that no row names it now.
#[test]
fn a_file_of_the_surface_that_left_which_the_tree_still_holds_is_a_finding_at_the_file() {
    let fake = machine("changes/records-removed.toml\0")
        .with_file("/r/changes/records-removed.toml", &removal_of("records.v1"))
        .with_file("/r/b/two.json", "{}\n");

    let run = run("verify --fast", &fake);

    assert_eq!(
        run.out,
        [
            "[surfaces] b/two.json:1: The surface `records.v1` named this file at the base of the change, and no row of `tools/xtask/surfaces.toml` names it now. — fix: Name the file in the `files` of a row of `tools/xtask/surfaces.toml`, or remove it in the change that removes its surface."
        ]
    );
}

/// A file of the kind `removed` that the change brings names a surface
/// that left the table, and one that waits is not held again.
///
/// Scenario: the change takes `records.v1` out of the table and adds its
/// file of the kind `removed`. `changes/` also holds a file of the kind
/// `removed` that names `ledger.v1`, which neither table holds. It is run
/// twice: with that file waiting, outside the changed set; and with it
/// added by the change.
///
/// Expected behavior:
/// - waiting: the run prints nothing and exits clean, since the file is
///   not held again;
/// - added: the run prints one `CHANGE-001` finding, at line 4 of the
///   file, for `ledger.v1`, which is neither a row nor a surface that left.
#[test]
fn a_file_of_the_kind_removed_that_the_change_brings_names_a_surface_that_left() {
    let waiting = machine("changes/records-removed.toml\0")
        .with_file("/r/changes/records-removed.toml", &removal_of("records.v1"))
        .with_file("/r/changes/ledger-removed.toml", &removal_of("ledger.v1"));

    let run_waiting = run("verify --fast", &waiting);

    assert_eq!(
        (run_waiting.exit, &run_waiting.out),
        (Exit::Clean, &Vec::new())
    );

    let added = machine("changes/ledger-removed.toml\0changes/records-removed.toml\0")
        .with_file("/r/changes/records-removed.toml", &removal_of("records.v1"))
        .with_file("/r/changes/ledger-removed.toml", &removal_of("ledger.v1"));

    let run_added = run("verify --fast", &added);

    assert_eq!(
        run_added.out,
        [
            "[CHANGE-001] changes/ledger-removed.toml:4: `surfaces` names `ledger.v1`, which is no surface of `tools/xtask/surfaces.toml`. — fix: Name the surface as the table spells it; the nearest is `output.v1`."
        ]
    );
}

/// A base that holds no table held no surface, so that each row of the
/// tree's table is one that the change adds.
///
/// Scenario: the change touches the table, and the base holds no file at
/// its path, as in the change that brings the table. No file is brought.
///
/// Expected behavior:
/// - the findings are one `CHANGE-002`, at line 1 of the table, the row of
///   `output.v1`: the change adds the surface;
/// - no finding says that a surface was removed.
#[test]
fn a_base_that_holds_no_table_held_no_surface() {
    let fake = machine("").answering("git ls-tree -r -z --name-only", exits(0, ""));

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        ["[CHANGE-002] tools/xtask/surfaces.toml:1"]
    );
    assert!(
        run.out[0].contains("adds the surface `output.v1` to the table"),
        "{:?}",
        run.out
    );
}

/// A surface's file renamed, with its row pointed at the new name, owes a
/// file for the surface, at the name that the file left.
///
/// Scenario: by hand, a change against `main` removes `a/one.json`, adds
/// `a/one.schema.json`, and alters the table: at the base the row
/// `output.v1` named the first file, and in the tree it names the second.
/// The change brings no file under `changes/`; a commit of the branch
/// answers for the root hub, which the removed file would else owe.
///
/// Expected behavior:
/// - the run exits with findings;
/// - it prints one `CHANGE-002` finding, at the file removed, which says
///   that the change removes a file that states `output.v1`.
#[test]
fn a_surface_s_file_renamed_with_its_row_pointed_at_the_new_name_owes_a_file_for_the_surface() {
    let fake = Fake::clean()
        .in_git(
            "M\0tools/xtask/surfaces.toml\0D\0a/one.json\0",
            "a/one.schema.json\0",
        )
        .with_file(
            SURFACES.0,
            "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/one.schema.json\"]\n",
        )
        .with_file("/r/a/one.schema.json", "{}\n")
        .answering(
            "git ls-tree -r -z --name-only",
            exits(0, "tools/xtask/surfaces.toml\0"),
        )
        .answering(
            "git show 0123456789ab:./tools/xtask/surfaces.toml",
            exits(
                0,
                "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/one.json\"]\n",
            ),
        )
        .answering(
            "trailers:key=Guides-Ack",
            exits(
                0,
                "Guides-Ack: AGENTS.md, no rule of the hub names the file\n",
            ),
        );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[CHANGE-002] a/one.json:1: The change against `main` removes this file, which states the surface `output.v1`, and no file under `changes/` that it adds, or whose words it alters, names that surface. — fix: Add a file to `changes/`, named for the change in lower-case words joined by `-` and ended with `.toml`, with the licence line first and then `kind`, `breaks`, `surfaces = [\"output.v1\"]` and `text`; `docs/versioning.md` gives the form."
        ]
    );
}
