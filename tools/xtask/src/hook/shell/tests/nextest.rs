// SPDX-License-Identifier: MIT OR Apache-2.0
//! nextest's own options before its subcommand: a run after them is judged
//! as one without them, and one that neither list knows is refused where a
//! later word runs the tests.

use super::on_topic;
use crate::hook::shell::Refusal;
use crate::hook::shell::cargo::{NEXTEST_FLAGS, NEXTEST_VALUED};

/// The refusal of a whole run of nextest.
fn whole() -> Refusal {
    Refusal::WholeTests("cargo nextest run".to_owned())
}

/// A run of nextest after its own options is a run of every test, and a
/// subcommand that runs none goes ahead.
///
/// Scenario: `cargo nextest` with `--color always`, `--color=always`, `-v`
/// and `--manifest-path Cargo.toml` before `run --workspace`; `cargo nextest
/// --frobnicate run -p xtask`, whose option neither list knows; and the
/// neighbours `cargo nextest --color always list`, `cargo nextest -V`, and
/// `cargo nextest --frobnicate list -- run`, whose `run` is the tests' own.
///
/// Expected behavior:
/// - each of the four runs is refused as a whole run of `cargo nextest run`;
/// - the run after the option that neither list knows is refused too,
///   though it names its crate;
/// - the three neighbours go ahead.
#[test]
fn a_run_of_nextest_after_its_own_options_is_a_run_of_every_test() {
    let runs = [
        "cargo nextest --color always run --workspace",
        "cargo nextest --color=always run --workspace",
        "cargo nextest -v run --workspace",
        "cargo nextest --manifest-path Cargo.toml run --workspace",
    ];

    for line in runs {
        assert_eq!(on_topic(line), Some(whole()), "{line}");
    }
    assert_eq!(
        on_topic("cargo nextest --frobnicate run -p xtask"),
        Some(whole())
    );
    assert_eq!(on_topic("cargo nextest --color always list"), None);
    assert_eq!(on_topic("cargo nextest -V"), None);
    assert_eq!(on_topic("cargo nextest --frobnicate list -- run"), None);
}

/// Each of nextest's own options is read by its list: one that takes a
/// value takes the next word, or its value joined, and one that takes none
/// takes none.
///
/// Scenario: the members are the options of the two lists, written out in
/// this file as `cargo nextest --help` gives them: seven that take a value,
/// each with the value `x` after it, and the long ones also with `=x`
/// joined, and `-P` with `x` after it and nothing between; and eight that
/// take none. Each stands before `run -p xtask` and before
/// `run --workspace`.
///
/// Expected behavior:
/// - the tool's lists hold the options written here;
/// - with each option, the run that names its crate goes ahead;
/// - with each option, the run with `--workspace` is refused as a whole run
///   of `cargo nextest run`.
#[test]
fn each_of_nextests_own_options_is_read_by_its_list() {
    let valued = [
        "--color",
        "--manifest-path",
        "--config-file",
        "--user-config-file",
        "--tool-config-file",
        "-P",
        "--profile",
    ];
    let flags = [
        "--no-pager",
        "-v",
        "--verbose",
        "--override-version-check",
        "-h",
        "--help",
        "-V",
        "--version",
    ];
    assert_eq!((NEXTEST_VALUED, NEXTEST_FLAGS), (valued, flags));
    let mut before: Vec<String> = valued.iter().map(|option| format!("{option} x")).collect();
    before.extend(
        valued
            .iter()
            .filter(|option| option.starts_with("--"))
            .map(|option| format!("{option}=x")),
    );
    before.push("-Px".to_owned());
    before.extend(flags.iter().map(|option| (*option).to_owned()));

    for words in &before {
        let named = format!("cargo nextest {words} run -p xtask");
        let whole_run = format!("cargo nextest {words} run --workspace");
        assert_eq!(on_topic(&named), None, "{named}");
        assert_eq!(on_topic(&whole_run), Some(whole()), "{whole_run}");
    }
}
