// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the stage `changelog` does with a table of surfaces that does not
//! read, and with what lies under `changes/` beside the change's files, on
//! the fake machine alone.

use std::path::Path;

use xtask::finding::Exit;

use crate::fake::{SURFACES, heads, run};
use crate::upstream::recorded;

/// The case of six faulty files, where no file of a surface is touched.
const FORM: &str = include_str!("../cases/changelog/form.txt");

/// The case of a surface's file altered and another's removed, with no file
/// that answers.
const ALTERED: &str = include_str!("../cases/changelog/altered.txt");

/// The case of a change that owes nothing more.
const CONTROL: &str = include_str!("../cases/changelog/control.txt");

/// A table of surfaces that is missing is one finding, and nothing is
/// judged by it.
///
/// Scenario: the recorded case of six faulty files, on a machine whose tree
/// holds no table of surfaces.
///
/// Expected behavior:
/// - the run exits with findings;
/// - it prints one `[surfaces]` finding at the table's first line, which
///   says to restore it, and none of the six findings of the files.
#[test]
fn a_table_of_surfaces_that_is_missing_is_one_finding_and_nothing_is_judged_by_it() {
    let mut fake = recorded(FORM).fake;
    fake.files.retain(|(path, _)| path != Path::new(SURFACES.0));

    let run = run("verify --fast --base main", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[surfaces] tools/xtask/surfaces.toml:1: The table of surfaces, `tools/xtask/surfaces.toml`, is missing or is not UTF-8 text. — fix: Restore `tools/xtask/surfaces.toml`, which holds one row for each surface that `docs/versioning.md` lists."
        ]
    );
}

/// A table of surfaces with a fault is its findings alone, and nothing is
/// judged by it.
///
/// Scenario: the recorded case of a surface's file altered and another's
/// removed, on a machine whose table holds one row with a tier that is no
/// tier, at line 3.
///
/// Expected behavior:
/// - the run exits with findings;
/// - it prints one `[surfaces]` finding at line 3 of the table, and neither
///   of the two findings of the change.
#[test]
fn a_table_of_surfaces_with_a_fault_is_its_findings_alone() {
    let fake = recorded(ALTERED).fake.with_file(
        SURFACES.0,
        "[[surface]]\nname = \"output.v1\"\ntier = \"internal\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n",
    );

    let run = run("verify --fast --base main", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[surfaces] tools/xtask/surfaces.toml:3"]);
}

/// A file under `changes/` whose name opens with a dot is no change's file,
/// and a Markdown file there is held to the form like any other.
///
/// Scenario: the recorded control, on a machine whose `changes/` also holds
/// `.gitkeep`, an empty file; then on one whose `changes/` also holds
/// `README.md`, a file of one line of prose.
///
/// Expected behavior:
/// - with `.gitkeep`, the run prints nothing and exits clean: the file is
///   not held to the form;
/// - with `README.md`, the run prints three `CHANGE-001` findings at the
///   file's first line: for its name, for its first line, and for a text
///   that is not TOML.
#[test]
fn a_file_that_opens_with_a_dot_is_no_change_s_file_and_a_markdown_file_is_held_to_the_form() {
    let hidden = recorded(CONTROL).fake.with_file("/r/changes/.gitkeep", "");

    let run_hidden = run("verify --fast --base main", &hidden);

    assert_eq!(
        (run_hidden.exit, &run_hidden.out),
        (Exit::Clean, &Vec::new())
    );

    let prose = recorded(CONTROL)
        .fake
        .with_file("/r/changes/README.md", "The changes that wait.\n");

    let run_prose = run("verify --fast --base main", &prose);

    assert_eq!(
        heads(&run_prose.out),
        [
            "[CHANGE-001] changes/README.md:1",
            "[CHANGE-001] changes/README.md:1",
            "[CHANGE-001] changes/README.md:1",
        ]
    );
}

/// A folder under `changes/` is one finding, since it is no file of text.
///
/// Scenario: the recorded control, on a machine whose `changes/` also holds
/// a folder, `old`, with a file in it.
///
/// Expected behavior:
/// - the run prints one `CHANGE-001` finding at `changes/old`, which says
///   that it is no file of text and that everything directly under
///   `changes/` is a change's file.
#[test]
fn a_folder_under_changes_is_one_finding_since_it_is_no_file_of_text() {
    let folder = recorded(CONTROL)
        .fake
        .with_file("/r/changes/old/describe-command.toml", "");

    let run = run("verify --fast --base main", &folder);

    assert_eq!(
        run.out,
        [
            "[CHANGE-001] changes/old:1: `changes/old` is not a file of UTF-8 text, so it is no change's file. — fix: Write it as a TOML file in UTF-8, or remove it; everything directly under `changes/` is a change's file."
        ]
    );
}
