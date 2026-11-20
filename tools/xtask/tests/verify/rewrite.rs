// SPDX-License-Identifier: MIT OR Apache-2.0
//! `verify` rewrites no file: the stages that run tests start their programs
//! without the variables that tell a test to rewrite what it compares with,
//! and `verify` says so when one was set. The fake machine is outside a git
//! repository here, so every stage that the command line asks for runs.

use xtask::finding::Exit;

use crate::fake::{Fake, run};

/// The note that `verify` adds when `GOLDENS` was set and tests ran.
const NOTE: &str = "note: the tests ran without `GOLDENS`, set in the environment, so that `verify` rewrites no file. To rewrite the files that a test compares with, run the test's own command.";

/// A machine whose environment tells a golden test to rewrite its files.
fn rewriting() -> Fake {
    Fake::clean().with_var("GOLDENS", "overwrite")
}

/// The stages that run tests start their programs without the variable that
/// tells a test to rewrite what it compares with.
///
/// Scenario: `GOLDENS=overwrite` is set in the environment that `verify` is
/// started with.
///
/// Expected behavior:
/// - nextest is started once, and does not find `GOLDENS` set;
/// - the doc tests are started once, and do not find it set either.
#[test]
fn the_stages_that_run_tests_start_their_programs_without_the_variable() {
    let fake = rewriting();

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(fake.found("nextest run", "GOLDENS"), [None]);
    assert_eq!(fake.found("cargo test --doc", "GOLDENS"), [None]);
}

/// Nothing else of the environment changes.
///
/// Scenario: `GOLDENS` and `HOME` are both set in the environment that
/// `verify` is started with.
///
/// Expected behavior:
/// - each stage that runs no test starts its program with `GOLDENS` as it
///   was set;
/// - nextest and the doc tests find `HOME` as it was set;
/// - a variable that a stage sets for its own program is still set.
#[test]
fn every_other_program_and_every_other_variable_pass_as_they_are() {
    let fake = rewriting().with_var("HOME", "/home");

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    for stage in ["cargo fmt", "cargo clippy", "cargo doc", "reuse lint"] {
        assert_eq!(
            fake.found(stage, "GOLDENS"),
            [Some("overwrite".to_owned())],
            "{stage}"
        );
    }
    for stage in ["nextest run", "cargo test --doc"] {
        assert_eq!(
            fake.found(stage, "HOME"),
            [Some("/home".to_owned())],
            "{stage}"
        );
    }
    assert_eq!(
        fake.found("cargo clippy", "CARGO_BUILD_WARNINGS"),
        [Some("deny".to_owned())]
    );
}

/// `verify` says in its last note that the tests ran without a variable that
/// was set.
///
/// Scenario: `GOLDENS=overwrite` is set, and `verify --tests` runs the two
/// stages that run tests, which find nothing.
///
/// Expected behavior:
/// - the run exits clean: a note moves no exit;
/// - the last line on standard error is the note, which names `GOLDENS`,
///   says that the tests ran without it and that the test's own command
///   rewrites the files;
/// - the note is printed once.
#[test]
fn verify_says_in_its_last_note_that_the_tests_ran_without_a_variable_that_was_set() {
    let fake = rewriting();

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.err.last().map(String::as_str), Some(NOTE));
    assert_eq!(run.err.iter().filter(|line| *line == NOTE).count(), 1);
}

/// With no such variable set, `verify` adds no note.
///
/// Scenario: the environment sets `HOME` and not `GOLDENS`, and `verify
/// --tests` runs the two stages that run tests.
///
/// Expected behavior:
/// - no line on standard error is the note;
/// - the last line is the one on the whole run.
#[test]
fn with_no_such_variable_set_verify_adds_no_note() {
    let fake = Fake::clean().with_var("HOME", "/home");

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(run.err.iter().all(|line| !line.contains("ran without")));
    assert!(
        run.err
            .last()
            .is_some_and(|line| line.starts_with("note: `verify` ran "))
    );
}

/// With the variable set and no test run, `verify` adds no note.
///
/// Scenario: `GOLDENS=overwrite` is set; `verify --fast` runs the lints
/// alone, and then, in git, `verify` judges a change to a document alone,
/// for which neither stage that runs tests runs.
///
/// Expected behavior:
/// - neither run starts nextest or the doc tests;
/// - neither run prints the note: no test ran without the variable.
#[test]
fn with_the_variable_set_and_no_test_run_verify_adds_no_note() {
    let lints_alone = rewriting();
    let a_document_alone = rewriting().in_git("M\0README.md\0", "");

    for (line, fake) in [
        ("verify --fast", &lints_alone),
        ("verify", &a_document_alone),
    ] {
        let run = run(line, fake);

        assert_eq!(run.exit, Exit::Clean, "{line}");
        assert!(
            !fake.ran("nextest run") && !fake.ran("cargo test"),
            "{line}"
        );
        assert!(
            run.err.iter().all(|line| !line.contains("ran without")),
            "{line}"
        );
    }
}
