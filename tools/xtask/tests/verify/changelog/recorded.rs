// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of `cases/changelog/`, each run again on the fake
//! machine and held to what its real run printed.

use xtask::finding::Exit;

use crate::fake::{heads, run};
use crate::upstream::recorded;

/// Runs a recorded case and holds it to what the real run printed, with the
/// exit that earns and a stage that ran; returns the start of each line.
fn replayed(case: &str) -> Vec<String> {
    let recorded = recorded(case);

    let run = run(&recorded.args, &recorded.fake);

    assert_eq!(run.out, recorded.printed);
    let exit = if recorded.printed.is_empty() {
        Exit::Clean
    } else {
        Exit::Findings
    };
    assert_eq!(run.exit, exit);
    assert!(
        run.err.iter().any(|line| line.starts_with(&format!(
            "note: `changelog` ran in 0.00 s, with {} finding(s) and 0 failed tool(s).",
            recorded.printed.len()
        ))),
        "{:?}",
        run.err
    );
    heads(&run.out)
}

/// Each fault of a change's file is a finding at its line.
///
/// Scenario: the change adds six files under `changes/`, each with one
/// fault: a name with upper-case letters; no `breaks`; a `text` of two
/// lines, at line 5; a key `behaviour`, at line 4; a surface that the table
/// does not hold, at line 4; and a kind that is none of the six, at line 2.
/// No pin moves.
///
/// Expected behavior:
/// - six `CHANGE-001` findings, one for each file, at those lines, and at
///   line 1 for the name and for the missing key;
/// - the lines are those that the real run printed, and no `CHANGE-002`.
#[test]
fn each_fault_of_a_change_s_file_is_a_finding_at_its_line() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/form.txt")),
        [
            "[CHANGE-001] changes/Upper-Case.toml:1",
            "[CHANGE-001] changes/missing-key.toml:1",
            "[CHANGE-001] changes/two-lines.toml:5",
            "[CHANGE-001] changes/unknown-key.toml:4",
            "[CHANGE-001] changes/unknown-surface.toml:4",
            "[CHANGE-001] changes/wrong-kind.toml:2",
        ]
    );
}

/// A pin moved with no file that names its surface is a finding at the pin.
///
/// Scenario: the change alters the schema of the line and brings no file
/// for it, though a file that names `output.v1` waits under `changes/`
/// untouched; it alters a golden of the JSON output, and the one file that
/// it brings names `registry.v1`, whose pin did not move.
///
/// Expected behavior:
/// - two `CHANGE-002` findings, one at the golden and one at the schema;
/// - the file that waits untouched answers for nothing, and the file that
///   names another surface answers for neither.
#[test]
fn a_pin_moved_with_no_file_that_names_its_surface_is_a_finding_at_the_pin() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/pins.txt")),
        [
            "[CHANGE-002] crates/faces/cli/tests/it/goldens/json/tree.json:1",
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1",
        ]
    );
}

/// A pin removed with no file that names its surface is a finding at the
/// pin.
///
/// Scenario: the change deletes one golden of the JSON output, and brings
/// no file.
///
/// Expected behavior:
/// - one `CHANGE-002` finding at the deleted golden, as the real run
///   printed it.
#[test]
fn a_pin_removed_with_no_file_that_names_its_surface_is_a_finding_at_the_pin() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/pin-removed.txt")),
        ["[CHANGE-002] crates/faces/cli/tests/it/goldens/json/bare.json:1"]
    );
}

/// A change that the lints admit prints nothing.
///
/// Scenario: the change alters the registry's data and brings a file that
/// names `registry.v1`; it alters a golden of the rendering for a person,
/// which pins nothing, and brings no file for it.
///
/// Expected behavior:
/// - the run prints nothing and exits clean, as the real one did, and the
///   stage ran.
#[test]
fn a_change_that_the_lints_admit_prints_nothing() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/control.txt")),
        [""; 0]
    );
}
