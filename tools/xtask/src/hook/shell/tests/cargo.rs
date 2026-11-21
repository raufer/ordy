// SPDX-License-Identifier: MIT OR Apache-2.0
//! A whole tier: `verify --all`, and a run of tests over the workspace.

use super::on_topic;
use crate::hook::shell::Refusal;
use crate::hook::shell::cargo::{PRINTS, WRAPPING};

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
pub(super) const WHOLE_TESTS: [&str; 34] = [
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
    "cargo test -p",
    "cargo nextest run --package",
    "cargo test --manifest-path",
    "cargo test -p -- xtask",
    "cargo nextest run -p --no-fail-fast",
    "cargo test -p ''",
    "cargo test --package=",
    "cargo test -p=",
    "cargo test --manifest-path Cargo.toml",
    "cargo test --manifest-path ./Cargo.toml",
    "cargo test --manifest-path=Cargo.toml",
    "cargo test --manifest-path crates/../Cargo.toml",
    "cargo test --manifest-path /r/crates/formats/Cargo.toml",
    "cargo test --manifest-path crates/formats",
    "cargo test -p '*'",
    "cargo nextest run -p '*'",
    "cargo test --package 'importa-?li'",
    "cargo nextest run -p='[xy]task'",
    "cargo test -p xtask -p '*'",
    "cargo nextest run -p 'importa-*' -p xtask",
    "cargo test --package xtask --package='x?'",
    "cargo test --manifest-path crates/formats/Cargo.toml -p '*'",
];

/// The lines that run every test of the workspace behind a subcommand of
/// cargo, each with the command that its refusal names.
pub(super) const WRAPPED_TESTS: [(&str, &str); 14] = [
    (
        "cargo llvm-cov nextest --workspace",
        "cargo llvm-cov nextest",
    ),
    ("cargo llvm-cov nextest", "cargo llvm-cov nextest"),
    ("cargo llvm-cov test --all", "cargo llvm-cov test"),
    ("cargo hack test --workspace", "cargo hack test"),
    ("cargo hack --workspace test -p xtask", "cargo hack test"),
    ("cargo hack nextest r -p", "cargo hack nextest run"),
    ("cargo +nightly miri test", "cargo miri test"),
    ("cargo careful t", "cargo careful test"),
    ("cargo insta test --workspace", "cargo insta test"),
    ("cargo hack llvm-cov nextest", "cargo hack llvm-cov nextest"),
    ("cargo llvm-cov", "cargo llvm-cov"),
    ("cargo llvm-cov --workspace", "cargo llvm-cov"),
    (
        "cargo llvm-cov --lcov --output-path lcov.info",
        "cargo llvm-cov",
    ),
    ("cargo hack llvm-cov", "cargo hack llvm-cov"),
];

/// The subcommands of cargo that run another of its commands, with their
/// shapes, as this test states them: the name, the options that take a
/// value, and whether `nextest` after it runs the tests with no `run`.
const SHAPES: [(&str, &[&str], bool); 5] = [
    ("careful", &[], false),
    (
        "hack",
        &[
            "-p",
            "--package",
            "--exclude",
            "--manifest-path",
            "-F",
            "--features",
            "--skip",
            "--exclude-features",
            "--include-features",
            "--depth",
            "--group-features",
            "--mutually-exclusive-features",
            "--at-least-one-of",
            "--version-range",
            "--version-step",
            "--partition",
            "--log-group",
        ],
        false,
    ),
    ("insta", &["--color"], false),
    (
        "llvm-cov",
        &[
            "-p",
            "--package",
            "--exclude",
            "--exclude-from-test",
            "--exclude-from-report",
            "--manifest-path",
            "-F",
            "--features",
            "--output-path",
            "--output-dir",
            "--failure-mode",
            "--ignore-filename-regex",
            "--fail-under-functions",
            "--fail-under-lines",
            "--fail-under-regions",
            "--fail-uncovered-functions",
            "--fail-uncovered-lines",
            "--fail-uncovered-regions",
            "--dep-coverage",
            "-j",
            "--jobs",
            "--profile",
            "--cargo-profile",
            "--target",
            "--color",
            "--config",
            "-Z",
        ],
        true,
    ),
    ("miri", &[], false),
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
/// Scenario: the 34 lines of `WHOLE_TESTS`: `cargo test`, its alias `t` and
/// `cargo nextest run`, its alias `r`, bare, with `--workspace` or `--all`
/// beside a crate, and with a crate named only after `--`; the
/// program `cargo-nextest`, bare and behind a path; eight lines whose
/// option names no crate: `-p`, `--package` and `--manifest-path` as the
/// last word, `-p` before `--`, before another option and before an empty
/// word, and `--package=` and `-p=` with nothing joined; six whose
/// `--manifest-path` is no manifest below the top: the top's own, alone,
/// behind `./` and joined, one that leads through `..`, one from the
/// machine's root, and a folder; four whose name is a pattern, by `*`,
/// `?` and `[…]`, after `-p` and `--package` and joined; and four that name
/// one crate and give a pattern beside it, after it and before it, joined,
/// and beside a manifest below the top.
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

/// A run of every test behind a subcommand of cargo is refused, and its
/// refusal names the subcommands.
///
/// Scenario: the fourteen lines of `WRAPPED_TESTS`: `test`, `t` and `nextest`
/// behind `llvm-cov`, `hack`, `miri`, `careful` and `insta`, with
/// `--workspace` or `--all` after the command or before it, naming no
/// crate, with `-p` and no name, behind a toolchain, and behind two
/// subcommands in a row; and `llvm-cov` with no command after it, alone,
/// with `--workspace`, with options of its own, and behind `hack`.
///
/// Expected behavior:
/// - each line is refused as a whole run of tests, named by `cargo`, the
///   subcommands in their order, and the command: `nextest` alone behind
///   `llvm-cov`, which runs it with no `run`, and no command where
///   `llvm-cov` runs the tests itself.
#[test]
fn a_run_of_every_test_behind_a_subcommand_of_cargo_is_refused() {
    for (line, command) in WRAPPED_TESTS {
        assert_eq!(
            on_topic(line),
            Some(Refusal::WholeTests(command.to_owned())),
            "{line}"
        );
    }
}

/// Behind a subcommand of cargo the command is the first word that is
/// neither its option nor an option's value.
///
/// Scenario: the members are the five subcommands of `SHAPES`, written out
/// in this file. For each: the subcommand with no command after it, alone
/// and before a flag `-x`; `test` after the subcommand and the flag; the
/// same with `check` before `test`; `test` after each of its options that
/// take a value, with the value `v`, and as that option's value; `nextest
/// run` after it; and `nextest` after it with no `run`, alone and before
/// `list`.
///
/// Expected behavior:
/// - the tool's table holds the five names, each with the options and the
///   answer that this file gives it;
/// - with no command after it, `llvm-cov` is refused as a whole run of
///   tests, which it runs itself, and the other four go ahead;
/// - behind each subcommand, `test` is refused as a whole run of tests;
/// - with `check` first, the line goes ahead: the command is `check`;
/// - after each option that takes a value, the value is no command, and
///   `test` is refused; as the value itself, `test` is no command: behind
///   `llvm-cov` the line is then its own run of every test, unless the
///   option is `-p` or `--package`, which `test` names a crate for, and
///   behind the other four it goes ahead;
/// - `nextest run` is refused behind each;
/// - `nextest` with no `run` is refused behind `llvm-cov`, alone and before
///   `list`, and goes ahead behind the other four.
#[test]
fn behind_a_subcommand_of_cargo_the_command_is_the_first_word_that_is_not_its_own() {
    let table: Vec<(&str, &[&str], bool)> = WRAPPING
        .iter()
        .map(|wrapping| (wrapping.name, wrapping.valued, wrapping.runs))
        .collect();
    assert_eq!(table, SHAPES);

    let whole = |command: &str| Some(Refusal::WholeTests(command.to_owned()));
    for (name, valued, runs) in SHAPES {
        let alone = if runs {
            whole(&format!("cargo {name}"))
        } else {
            None
        };
        for line in [format!("cargo {name}"), format!("cargo {name} -x")] {
            assert_eq!(on_topic(&line), alone, "{line}");
        }
        let refused = format!("cargo {name} -x test");
        assert_eq!(
            on_topic(&refused),
            whole(&format!("cargo {name} test")),
            "{refused}"
        );
        let passed = format!("cargo {name} -x check test");
        assert_eq!(on_topic(&passed), None, "{passed}");
        for option in valued {
            let line = format!("cargo {name} {option} v test --workspace");
            assert_eq!(
                on_topic(&line),
                whole(&format!("cargo {name} test")),
                "{line}"
            );
            let value = format!("cargo {name} {option} test");
            let names_a_crate = matches!(*option, "-p" | "--package");
            let expected = if names_a_crate { None } else { alone.clone() };
            assert_eq!(on_topic(&value), expected, "{value}");
        }
        let run = format!("cargo {name} nextest run");
        let named = if runs { "nextest" } else { "nextest run" };
        assert_eq!(
            on_topic(&run),
            whole(&format!("cargo {name} {named}")),
            "{run}"
        );
        for line in [
            format!("cargo {name} nextest"),
            format!("cargo {name} nextest list"),
        ] {
            let expected = runs.then(|| Refusal::WholeTests(format!("cargo {name} nextest")));
            assert_eq!(on_topic(&line), expected, "{line}");
        }
    }
}

/// A run that names its crate, and a command that only looks like a whole
/// tier, go ahead.
///
/// Scenario: `verify` without `--all`; `--all` given to `gen`; `--all`
/// before `verify`, which the tool itself refuses as no command; `cargo run`
/// of another crate with the words `verify --all`; runs of tests that name a
/// crate with `-p`, `--package` or `--manifest-path`, as the next word or
/// joined to the option; `--all` after `--`, which is the tests' own;
/// `cargo nextest list`, also with a filter named `run`; a build of the
/// workspace; runs behind a subcommand of cargo that name a crate, after the
/// command or before it; a subcommand of cargo with a command that runs no
/// test, `report`, `clean` and `show-env` of `llvm-cov` among them, or with
/// none where it runs none itself; `llvm-cov` with no command and a crate
/// named; a manifest below the top behind `./`; two crates named, each by
/// its own `-p`; a crate named beside the top's manifest; and a subcommand
/// that the table does not hold.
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
        "cargo test -p importa-cli",
        "cargo test -pxtask",
        "cargo test -p=xtask",
        "cargo nextest run --package=importa-cli",
        "cargo test --manifest-path=crates/formats/Cargo.toml",
        "cargo llvm-cov nextest -p xtask",
        "cargo llvm-cov --lcov --output-path lcov.info nextest --package xtask",
        "cargo hack -p xtask test",
        "cargo hack --each-feature test -p xtask",
        "cargo miri nextest run -p xtask",
        "cargo hack check --workspace",
        "cargo llvm-cov report",
        "cargo llvm-cov report --lcov --output-path lcov.info",
        "cargo llvm-cov clean --workspace",
        "cargo llvm-cov show-env",
        "cargo llvm-cov -p xtask",
        "cargo llvm-cov --package=importa-cli --lcov",
        "cargo hack",
        "cargo test --manifest-path ./crates/formats/Cargo.toml",
        "cargo test -p xtask -p importa-cli",
        "cargo test --manifest-path Cargo.toml -p xtask",
        "cargo watch -x test",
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

/// A run with an option that only prints its help or its version runs
/// nothing, and goes ahead.
///
/// Scenario: the members are the four options of `PRINTS`, written out in
/// this file, each after seven commands that the guard refuses without it:
/// `cargo test`, `cargo t`, `cargo nextest run`, `cargo llvm-cov`,
/// `cargo llvm-cov nextest`, `cargo hack test` and `cargo miri nextest run`;
/// then `--help` after `--`, where it is the tests' own.
///
/// Expected behavior:
/// - the tool's list holds the four options written here;
/// - with each option, each of the seven commands goes ahead;
/// - `cargo test -- --help` is refused as a whole run of tests.
#[test]
fn a_run_that_only_prints_help_or_a_version_goes_ahead() {
    let options = ["--help", "-h", "--version", "-V"];
    assert_eq!(PRINTS, options);

    for option in options {
        for command in [
            "cargo test",
            "cargo t",
            "cargo nextest run",
            "cargo llvm-cov",
            "cargo llvm-cov nextest",
            "cargo hack test",
            "cargo miri nextest run",
        ] {
            let line = format!("{command} {option}");
            assert_eq!(on_topic(&line), None, "{line}");
        }
    }
    assert_eq!(
        on_topic("cargo test -- --help"),
        Some(Refusal::WholeTests("cargo test".to_owned()))
    );
}

/// A print word lets a run go only where the words after the run's command
/// are print words and nothing else; elsewhere the run is judged as if it
/// were not there.
///
/// Scenario: seven lines in which a print word stands beside other words
/// after the command, where it may be an option's value:
/// `cargo test --workspace` with `--features -h`, `--exclude -V`, `-j -h`,
/// `--config -V` and `--test -h`, `cargo nextest run -E -h`, and
/// `cargo test --workspace --help`; as the control, `cargo test -p xtask
/// --features -h`, which names its crate; and the three lines in which print
/// words stand alone after the command: `cargo test --help`,
/// `cargo llvm-cov --help` and `cargo llvm-cov nextest --version`.
///
/// Expected behavior:
/// - each of the seven is refused as a whole run of tests, by the command
///   that its refusal names: `cargo test`, or `cargo nextest run`;
/// - the control goes ahead: without its print word it names one crate;
/// - each of the three goes ahead.
#[test]
fn a_print_word_lets_a_run_go_only_where_it_stands_alone_after_the_command() {
    let beside = [
        ("cargo test --workspace --features -h", "cargo test"),
        ("cargo test --workspace --exclude -V", "cargo test"),
        ("cargo test --workspace -j -h", "cargo test"),
        ("cargo test --workspace --config -V", "cargo test"),
        ("cargo test --workspace --test -h", "cargo test"),
        ("cargo nextest run -E -h", "cargo nextest run"),
        ("cargo test --workspace --help", "cargo test"),
    ];
    let alone = [
        "cargo test --help",
        "cargo llvm-cov --help",
        "cargo llvm-cov nextest --version",
    ];

    for (line, command) in beside {
        assert_eq!(
            on_topic(line),
            Some(Refusal::WholeTests(command.to_owned())),
            "{line}"
        );
    }
    assert_eq!(on_topic("cargo test -p xtask --features -h"), None);
    for line in alone {
        assert_eq!(on_topic(line), None, "{line}");
    }
}
