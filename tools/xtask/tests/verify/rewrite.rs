// SPDX-License-Identifier: MIT OR Apache-2.0
//! `verify` rewrites no file: the stages that run tests start their programs
//! without the variables that tell a test to rewrite what it compares with,
//! and `verify` says so when one was set; and where the tree's own cargo
//! configuration sets one, they start no program, and the entry is a
//! finding. The fake machine is outside a git repository here, so every
//! stage that the command line asks for runs.
//!
//! `cases/rewrite/` holds the `.cargo/config.toml` of two real runs in which
//! an edited golden was written again through it: the repository's own file
//! with an entry under `[env]`, as a string and as a table that forces it.

use xtask::finding::Exit;

use crate::fake::{Fake, run};

/// The note that `verify` adds when `GOLDENS` was set and tests ran.
const NOTE: &str = "note: the tests ran without `GOLDENS`, set in the environment, so that `verify` rewrites no file. To rewrite the files that a test compares with, run the test's own command.";

/// The repository's own cargo configuration, which sets no variable.
const OWN: &str = include_str!("../../../../.cargo/config.toml");
/// The configuration whose `[env]` sets `GOLDENS`, as a string, at line 7.
const PLAIN: &str = include_str!("cases/rewrite/plain.toml");
/// The same, as a table that forces the value, at line 7.
const FORCED: &str = include_str!("cases/rewrite/forced.toml");
/// Where the fake machine keeps the tree's cargo configuration.
const CONFIGURATION: &str = "/r/.cargo/config.toml";

/// The finding for an entry of `GOLDENS` at `line` of the file `path`.
fn entry(path: &str, line: u32) -> String {
    format!(
        "[rewrite] {path}:{line}: `{path}` sets `GOLDENS` for every program that cargo starts, and a test that finds it writes again the files it compares with, so no test was started. — fix: Remove the entry. To write the files again, run the test's own command with `GOLDENS` set."
    )
}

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

/// An entry for the variable in the tree's cargo configuration is a finding,
/// and no test is started.
///
/// Scenario: the tree's `.cargo/config.toml` is the one of each recorded
/// run, with `GOLDENS` under `[env]` as a string and as a forced table; each
/// is judged by `verify --tests` with the variable unset in the tool's own
/// environment, and set, as cargo sets it for the tool from that same entry.
///
/// Expected behavior:
/// - each run exits 1 with one line, the `[rewrite]` finding at line 7 of
///   the file, whatever the form of the entry;
/// - neither nextest nor the doc tests are started;
/// - the note of the doc tests says why they started nothing;
/// - no note says that the tests ran without the variable: none ran.
#[test]
fn an_entry_for_the_variable_in_the_tree_s_cargo_configuration_is_a_finding_and_no_test_starts() {
    for (form, configuration) in [("a string", PLAIN), ("a forced table", FORCED)] {
        for fake in [Fake::clean(), rewriting()] {
            let fake = fake.with_file(CONFIGURATION, configuration);

            let run = run("verify --tests", &fake);

            assert_eq!(run.exit, Exit::Findings, "{form}");
            assert_eq!(run.out, [entry(".cargo/config.toml", 7)], "{form}");
            assert!(
                !fake.ran("nextest run") && !fake.ran("cargo test"),
                "{form}"
            );
            assert!(
                run.err.contains(&"note: `doctest` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It started no test: the tree's cargo configuration sets a variable that tells a test to rewrite what it compares with, and `[rewrite]` says where.".to_owned()),
                "{form}: {:?}",
                run.err
            );
            assert!(
                run.err.iter().all(|line| !line.contains("ran without")),
                "{form}"
            );
        }
    }
}

/// A configuration that sets no listed variable gives no finding, and the
/// tests start.
///
/// Scenario: the tree's `.cargo/config.toml` is the repository's own, which
/// has no `[env]`; then the same with an `[env]` that sets other variables,
/// two of them named like the listed one, and with `GOLDENS` as a key of
/// another table.
///
/// Expected behavior:
/// - each run exits clean and prints no finding;
/// - nextest and the doc tests are each started once.
#[test]
fn a_configuration_that_sets_no_listed_variable_gives_no_finding() {
    let others = format!(
        "{OWN}GOLDENS = \"overwrite\"\n\n[env]\nRUST_BACKTRACE = \"1\"\nGOLDENS_DIR = \"overwrite\"\ngoldens = {{ value = \"overwrite\", force = true }}\n"
    );
    for (which, configuration) in [("the repository's own", OWN), ("other variables", &others)] {
        let fake = Fake::clean().with_file(CONFIGURATION, configuration);

        let run = run("verify --tests", &fake);

        assert_eq!(run.exit, Exit::Clean, "{which}");
        assert_eq!(run.out, Vec::<String>::new(), "{which}");
        assert_eq!(fake.lines("nextest run").len(), 1, "{which}");
        assert_eq!(fake.lines("cargo test --doc").len(), 1, "{which}");
    }
}

/// The older name of the configuration is read too.
///
/// Scenario: the entry is in `.cargo/config`, the name that cargo still
/// reads and takes where both files are there; first alone, then beside a
/// `.cargo/config.toml` that holds the entry as well.
///
/// Expected behavior:
/// - alone, the one finding is at line 7 of `.cargo/config`, and no test is
///   started;
/// - with both, each file has its finding, the older name first as the
///   findings are sorted.
#[test]
fn the_older_name_of_the_configuration_is_read_too() {
    let alone = Fake::clean().with_file("/r/.cargo/config", PLAIN);
    let both = Fake::clean()
        .with_file("/r/.cargo/config", PLAIN)
        .with_file(CONFIGURATION, FORCED);

    let older = run("verify --tests", &alone);
    let each = run("verify --tests", &both);

    assert_eq!(older.exit, Exit::Findings);
    assert_eq!(older.out, [entry(".cargo/config", 7)]);
    assert!(!alone.ran("nextest run") && !alone.ran("cargo test"));
    assert_eq!(
        each.out,
        [entry(".cargo/config", 7), entry(".cargo/config.toml", 7)]
    );
}

/// An entry in a file that the configuration includes is a finding too.
///
/// Scenario: the tree's `.cargo/config.toml` is the repository's own with an
/// `include` of `more.toml` before it; `.cargo/more.toml` includes the first
/// file again, and sets `GOLDENS` under `[env]` at its line 3.
///
/// Expected behavior:
/// - the one finding is at line 3 of `.cargo/more.toml`, once, though the
///   two files include each other;
/// - no test is started.
#[test]
fn an_entry_in_a_file_that_the_configuration_includes_is_a_finding_too() {
    let fake = Fake::clean()
        .with_file(CONFIGURATION, &format!("include = [\"more.toml\"]\n{OWN}"))
        .with_file(
            "/r/.cargo/more.toml",
            "include = \"config.toml\"\n[env]\nGOLDENS = \"overwrite\"\n",
        );

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [entry(".cargo/more.toml", 3)]);
    assert!(!fake.ran("nextest run") && !fake.ran("cargo test"));
}
