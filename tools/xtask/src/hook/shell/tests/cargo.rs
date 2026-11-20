// SPDX-License-Identifier: MIT OR Apache-2.0
//! A whole tier: `verify --all`, and a run of tests over the workspace.

use super::on_topic;
use crate::hook::shell::Refusal;

/// The lines that run `verify --all`, through cargo or the built program.
pub(super) const WHOLE_VERIFY: [&str; 10] = [
    "cargo xtask verify --all",
    "cargo xtask verify --fast --base main --all",
    "cargo run -q -p xtask -- verify --all",
    "cargo run --package=xtask -- verify --all",
    "cargo run --package xtask -- verify --all",
    "cargo run -pxtask -- verify --all",
    "cargo run --bin xtask -- verify --all",
    "cargo run --bin=xtask -- verify --all",
    "/c/importa/xtask/ab-cd/xtask verify --all",
    "./target/debug/xtask verify --all",
];

/// The lines that run every test of the workspace.
pub(super) const WHOLE_TESTS: [&str; 12] = [
    "cargo test",
    "cargo t",
    "cargo +stable test --workspace",
    "cargo test --all -p xtask",
    "cargo test -- -p",
    "cargo nextest run",
    "cargo nextest r",
    "cargo --locked nextest run --workspace",
    "cargo nextest run --workspace -p xtask",
    "cargo nextest run -E 'test(/^lints::/)'",
    "cargo-nextest nextest run --workspace",
    "/usr/local/bin/cargo-nextest nextest run",
];

/// `verify --all` is refused however the tool is started.
///
/// Scenario: the ten lines of `WHOLE_VERIFY`: the tool through `cargo xtask`,
/// through `cargo run` with each way of naming it, and as a built program.
///
/// Expected behavior:
/// - each line is refused as a whole `verify`.
#[test]
fn verify_over_the_whole_workspace_is_refused() {
    for line in WHOLE_VERIFY {
        assert_eq!(on_topic(line), Some(Refusal::WholeVerify), "{line}");
    }
}

/// A run of tests that asks for the workspace, or names no crate, is
/// refused.
///
/// Scenario: the twelve lines of `WHOLE_TESTS`: `cargo test`, its alias `t` and
/// `cargo nextest run`, its alias `r`, bare, with `--workspace` or `--all`
/// beside a crate, and with a crate named only after `--`; and the
/// program `cargo-nextest`, bare and behind a path.
///
/// Expected behavior:
/// - each line is refused as a whole run of tests, named `cargo test` or
///   `cargo nextest run` after the command it starts.
#[test]
fn a_run_of_every_test_is_refused() {
    for line in WHOLE_TESTS {
        let command = if line.contains("nextest") {
            "cargo nextest run"
        } else {
            "cargo test"
        };
        assert_eq!(
            on_topic(line),
            Some(Refusal::WholeTests(command.to_owned())),
            "{line}"
        );
    }
}

/// A run that names its crate, and a command that only looks like a whole
/// tier, go ahead.
///
/// Scenario: `verify` without `--all`; `--all` given to `gen`; `--all`
/// before `verify`, which the tool itself refuses as no command; `cargo run`
/// of another crate with the words `verify --all`; runs of tests that name a
/// crate with `-p`, `--package` or `--manifest-path`; `--all` after `--`,
/// which is the tests' own; `cargo nextest list`, also with a filter named
/// `run`; and a build of the workspace.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn a_run_that_names_its_crate_goes_ahead() {
    for line in [
        "cargo xtask verify",
        "cargo xtask verify --fast --base origin/main",
        "cargo xtask gen --all",
        "cargo xtask --all verify",
        "cargo run -p importa -- verify --all",
        "cargo nextest run -p xtask",
        "cargo nextest run --package importa-cli -E 'test(/^it::/)'",
        "cargo test --manifest-path crates/formats/Cargo.toml",
        "cargo test -p xtask -- --all",
        "cargo nextest list",
        "cargo nextest list run",
        "cargo build --workspace --tests",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// The value of an option before cargo's command is no command.
///
/// Scenario: `cargo`, then each of `--config`, `--color`, `-C` and `-Z` with
/// the value `x`, then `test`.
///
/// Expected behavior:
/// - each line is refused as a whole run of tests, since `test` is still
///   the command.
#[test]
fn the_value_of_an_option_before_cargos_command_is_no_command() {
    for option in ["--config", "--color", "-C", "-Z"] {
        assert_eq!(
            on_topic(&format!("cargo {option} x test")),
            Some(Refusal::WholeTests("cargo test".to_owned())),
            "{option}"
        );
    }
}
