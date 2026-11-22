// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gh`, which `land` asks GitHub through, held by `cargo xtask doctor` to
//! its least version in `[package.metadata.needs]`, on the fake machine.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, MANIFEST, exits, manifest, run, tool_lines};

/// What `gh` prints for its version, at `version`.
fn reporting(version: &str) -> Answer {
    exits(
        0,
        &format!(
            "gh version {version} (2026-04-28)\nhttps://github.com/cli/cli/releases/tag/v{version}\n"
        ),
    )
}

/// What every finding and failure of `gh` gives as its fix.
const INSTALL: &str =
    "Install GitHub's command line, `gh`, at 2.92.0 or later, and put it on `PATH`.";

/// `doctor` passes a `gh` at its least version or later, by number.
///
/// Scenario: `doctor` runs on the clean machine, whose manifest needs `gh`
/// 2.92.0 and whose `gh` reports 2.92.0; then with a `gh` that reports
/// 2.104.0, the version of GitHub's runner, one that reports 2.100.0,
/// which is below the least as text, and one that reports 2.93.0-rc1, a
/// pre-release above it.
///
/// Expected behavior:
/// - each exits clean, with no finding.
#[test]
fn doctor_passes_a_gh_at_its_least_version_or_later_by_number() {
    for version in ["2.92.0", "2.104.0", "2.100.0", "2.93.0-rc1"] {
        let run = run(
            "doctor",
            &Fake::clean().answering("gh --version", reporting(version)),
        );

        assert_eq!(run.exit, Exit::Clean, "{version}");
        assert_eq!(run.out, Vec::<String>::new(), "{version}");
    }
}

/// A `gh` below its least version is `PIN-001` at the line that states it.
///
/// Scenario: `doctor` runs on the clean machine with a `gh` that reports
/// 2.91.9; the manifest states `gh = "2.92.0"` under
/// `[package.metadata.needs]`.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly the one finding of `PIN-001`, at the
///   manifest's line that states `gh`, which names the version reported
///   and the least, with the fix that installs `gh` at the least.
#[test]
fn a_gh_below_its_least_version_is_pin_001_at_the_line_that_states_it() {
    let line = manifest("0.13.6")
        .lines()
        .position(|text| text == "gh = \"2.92.0\"")
        .expect("the fake manifest needs `gh`")
        + 1;

    let run = run(
        "doctor",
        &Fake::clean().answering("gh --version", reporting("2.91.9")),
    );

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[PIN-001] tools/xtask/Cargo.toml:{line}: `gh --version` reports 2.91.9, and `cargo xtask land` needs 2.92.0 at least. — fix: {INSTALL}"
        )]
    );
}

/// A `gh` that is missing is a note, and one that reports no version has
/// failed.
///
/// Scenario: `doctor` runs on the clean machine with no `gh` on `PATH`;
/// then with a `gh` that prints `not a version` for its version.
///
/// Expected behavior:
/// - the first exits clean, with no finding, and its one note says that
///   `gh` is not on `PATH`, that `cargo xtask land` needs it at 2.92.0 or
///   later, and that no other command does;
/// - the second exits with a failed tool, with no finding, and its one line
///   of a failed tool says that `gh --version` reported no version that
///   `doctor` can compare, and what it printed, with the fix that installs
///   `gh` at its least version.
#[test]
fn a_gh_that_is_missing_is_a_note_and_one_that_reports_no_version_has_failed() {
    let missing = run(
        "doctor",
        &Fake::clean().answering("gh --version", Answer::Missing),
    );
    let wordless = run(
        "doctor",
        &Fake::clean().answering("gh --version", exits(0, "not a version\n")),
    );

    assert_eq!(missing.exit, Exit::Clean);
    assert_eq!(missing.out, Vec::<String>::new());
    assert_eq!(
        missing.err,
        [
            "note: `gh` is not on `PATH`: `cargo xtask land` needs it at 2.92.0 or later, and no other command does."
        ]
    );
    assert_eq!(wordless.exit, Exit::ToolFailed);
    assert_eq!(wordless.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&wordless.err),
        [format!(
            "tool `gh` failed: `gh --version` reported no version that `doctor` can compare. It printed: not a version. — fix: {INSTALL}"
        )]
    );
}

/// A manifest that states no least version of `gh` is `PIN-001` at the
/// table, or at its first line where it holds no table.
///
/// Scenario: `doctor` runs on the clean machine whose manifest holds the
/// table `[package.metadata.needs]` with no key, as its last line; then on
/// one whose manifest holds no such table.
///
/// Expected behavior:
/// - each exits with findings, with exactly one finding of `PIN-001` that
///   says `gh` has no least version and how to state it;
/// - the first is at the table's line, the second at line 1.
#[test]
fn a_manifest_that_states_no_least_version_of_gh_is_pin_001() {
    let stated = manifest("0.13.6");
    let keyless = stated.replace("gh = \"2.92.0\"\n", "");
    let tableless = keyless.replace("[package.metadata.needs]\n", "");
    let table = keyless.lines().count();

    let first = run("doctor", &Fake::clean().with_file(MANIFEST, &keyless));
    let second = run("doctor", &Fake::clean().with_file(MANIFEST, &tableless));

    let finding = |line: usize| {
        format!(
            "[PIN-001] tools/xtask/Cargo.toml:{line}: The program `gh` has no least version. — fix: Add `gh = \"<version>\"` under `[package.metadata.needs]` in `tools/xtask/Cargo.toml`, with the oldest version that `cargo xtask land` is proved on."
        )
    };
    assert_eq!(first.exit, Exit::Findings);
    assert_eq!(first.out, [finding(table)]);
    assert_eq!(second.exit, Exit::Findings);
    assert_eq!(second.out, [finding(1)]);
}
