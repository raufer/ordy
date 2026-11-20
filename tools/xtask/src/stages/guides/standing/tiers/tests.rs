// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which command `GUIDE-007` reads as a run of a whole tier, through the
//! guard's own judgment, and where in a guide a command is one that the
//! guide prescribes.

use super::{Whole, findings, whole};
use crate::stages::guides::roster::{Guide, Kind};

/// What mends a prescribed run of a whole tier.
const FIX: &str = "Prescribe `cargo xtask verify`, which runs what a change affects, or one crate's tests with `-p <crate>`; a rule that forbids the command names it in a code span of its prose, outside `## Commands`.";

/// The lines that `GUIDE-007` prints for a hub at `tools/AGENTS.md`.
fn printed(text: &str) -> Vec<String> {
    let guide = Guide {
        path: "tools/AGENTS.md".to_owned(),
        kind: Kind::Hub,
        text: text.to_owned(),
    };
    findings(&guide).iter().map(ToString::to_string).collect()
}

/// `cargo xtask verify` with `--all` runs every stage, wherever the flag stands, and without it runs no whole tier.
///
/// Scenario: five command lines with `--all`: bare, with a base after it, with the flag last, with a comment after it, and the tool run through `cargo run`; and four without it, one of them with the flag in its comment alone and one that gives the flag to `gen`.
///
/// Expected behavior:
/// - each of the first five runs every stage;
/// - none of the other four runs a whole tier.
#[test]
fn verify_with_all_runs_every_stage_and_without_it_no_whole_tier() {
    for line in [
        "cargo xtask verify --all",
        "cargo xtask verify --all --base main",
        "cargo xtask verify --fast --base main --all",
        "cargo xtask verify --all  # every stage",
        "cargo run -p xtask -- verify --all",
    ] {
        assert_eq!(whole(line), Some(Whole::EveryStage), "{line}");
    }
    for line in [
        "cargo xtask verify",
        "cargo xtask verify --fast",
        "cargo xtask verify  # never with --all",
        "cargo xtask gen --all",
    ] {
        assert_eq!(whole(line), None, "{line}");
    }
}

/// A run of tests that names no crate runs every test of the workspace, in each of the four spellings and however the line reaches cargo.
///
/// Scenario: `cargo test`, `cargo t`, `cargo nextest run` and `cargo nextest r`, each bare; then with a filter and no crate; with a toolchain; after a variable; after another command and `&&`; inside quotes after `sh -c`; after a wrapping word with a value; with `-p` given to the test program after `--`; after a prompt and closed by `;`; inside round brackets; and after or before `;`, `&&`, `|` and `||` with no space around them.
///
/// Expected behavior:
/// - each runs every test of the workspace.
#[test]
fn a_run_of_tests_that_names_no_crate_runs_every_test_of_the_workspace() {
    for line in [
        "cargo test",
        "cargo t",
        "cargo nextest run",
        "cargo nextest r",
        "cargo nextest run -E 'test(/guides/)'",
        "cargo +stable test",
        "GOLDENS=overwrite cargo nextest run",
        "cargo fmt --all && cargo test",
        "sh -c 'cargo test'",
        "timeout 600 cargo test",
        "cargo test -- -p xtask",
        "$ cargo test;",
        "  $ cargo t",
        "(cd crates/formats && cargo test)",
        "cargo fmt;cargo test",
        "cargo build&&cargo t",
        "cargo test|tee log",
        "true||cargo nextest run",
    ] {
        assert_eq!(whole(line), Some(Whole::EveryTest), "{line}");
    }
}

/// A run of tests that names a crate is let stand, in each way of naming one, and `--workspace` or `--all` asks for every crate whatever is named.
///
/// Scenario: eight runs that name a crate: with `-p` and a name, with `--package` and a name, with `--package=`, with the name joined to `-p`, by its manifest's path, the doc tests of one crate, one crate's tests by a filter, and one crate's tests with every feature; then three runs with `--workspace` or `--all`, one of which names a crate too.
///
/// Expected behavior:
/// - none of the eight runs a whole tier;
/// - each of the three runs every test of the workspace.
#[test]
fn a_run_that_names_a_crate_is_let_stand_and_one_with_workspace_is_not() {
    for line in [
        "cargo nextest run -p xtask",
        "cargo test --package importa-cli",
        "cargo test --package=importa-cli",
        "cargo test -pxtask",
        "cargo test --manifest-path crates/formats/Cargo.toml",
        "cargo test --doc -p importa-formats",
        "GOLDENS=overwrite cargo nextest run -p importa-cli -E 'test(every_answer)'",
        "cargo nextest run -p xtask --all-features",
    ] {
        assert_eq!(whole(line), None, "{line}");
    }
    for line in [
        "cargo nextest run --workspace",
        "cargo test --all",
        "cargo test -p xtask --workspace",
    ] {
        assert_eq!(whole(line), Some(Whole::EveryTest), "{line}");
    }
}

/// A line that runs no tests through cargo is no run of a tier, and neither is a line that the guard refuses for another reason.
///
/// Scenario: twelve lines: other commands of cargo; `nextest` with another word after it; the Python member's tests; a comment that names the run; a program of another name; a program that only prints the words; a commit whose message holds the words; an empty line; and two lines that the guard refuses for a push, one forced and one to `main`.
///
/// Expected behavior:
/// - none runs a whole tier.
#[test]
fn a_line_that_runs_no_tests_through_cargo_is_no_run_of_a_tier() {
    for line in [
        "cargo build",
        "cargo clippy --workspace --all-targets",
        "cargo nextest list",
        "cargo xtask doctor",
        "uv run pytest",
        "# cargo test runs everything",
        "mycargo test",
        "echo cargo test",
        "git commit -m 'cargo test passes'",
        "",
        "git push --force origin HEAD:topic",
        "git push origin main",
    ] {
        assert_eq!(whole(line), None, "{line}");
    }
}

/// A command is prescribed on a line of a code block and in a code span under `## Commands`, and only named in a code span of prose elsewhere.
///
/// Scenario: a hub whose rule forbids `cargo test` and `cargo xtask verify --all` in code spans of its prose; whose `## Commands` holds a fenced block with a run of one crate's tests and a run of every stage, and a line of prose with `cargo nextest run --workspace` in a code span; and whose `## Pointers` names `cargo t` in a code span.
///
/// Expected behavior:
/// - two findings: the run of every stage at line 11, in the fenced block, and the run of every test at line 14, in the code span under `## Commands`, each with what to prescribe in its place;
/// - the rule's two code spans, the run of one crate's tests and the code span under `## Pointers` give none.
#[test]
fn a_command_is_prescribed_in_a_code_block_and_under_commands_and_only_named_in_prose() {
    let hub = "A part.\n\n## Rules\n\n- **Run no whole tier:** never `cargo test`, and never `cargo xtask verify --all`.\n\n## Commands\n\n```sh\ncargo nextest run -p xtask  # this crate's tests\ncargo xtask verify --all  # everything\n```\n\nOr `cargo nextest run --workspace` by hand.\n\n## Pointers\n\n- `cargo t` is cargo's short form\n";

    assert_eq!(
        printed(hub),
        [
            format!(
                "[GUIDE-007] tools/AGENTS.md:11: The guide prescribes `cargo xtask verify --all # everything`, which runs every stage over the whole workspace, and no guide prescribes a run of a whole tier. — fix: {FIX}"
            ),
            format!(
                "[GUIDE-007] tools/AGENTS.md:14: The guide prescribes `cargo nextest run --workspace`, which runs every test of the workspace, since it asks for the workspace or names no crate, and no guide prescribes a run of a whole tier. — fix: {FIX}"
            ),
        ]
    );
}

/// A code block prescribes its commands in any section, fenced or indented, and a line that ends with a backslash is read with the line after it.
///
/// Scenario: a reference with no `## Commands`. A fenced block under another heading holds `cargo test` after a prompt; then a run of one crate's tests written over two lines, the crate on the second; then a run written over two lines that names no crate. An indented block holds `cargo t`.
///
/// Expected behavior:
/// - three findings: the run after the prompt at line 6, the run that names no crate at line 9, where it starts, and the indented one at line 13;
/// - the run of one crate's tests, whose first line alone names no crate, gives none.
#[test]
fn a_code_block_prescribes_its_commands_in_any_section_and_a_line_may_go_on() {
    let reference = "# Running\n\n## How\n\n```console\n$ cargo test\ncargo nextest run \\\n  -p xtask\ncargo nextest run \\\n  --no-fail-fast\n```\n\n    cargo t\n";

    let lines = printed(reference);

    assert_eq!(
        lines
            .iter()
            .map(|line| line.split(", which").next().unwrap_or_default())
            .collect::<Vec<_>>(),
        [
            "[GUIDE-007] tools/AGENTS.md:6: The guide prescribes `$ cargo test`",
            "[GUIDE-007] tools/AGENTS.md:9: The guide prescribes `cargo nextest run --no-fail-fast`",
            "[GUIDE-007] tools/AGENTS.md:13: The guide prescribes `cargo t`",
        ]
    );
}
