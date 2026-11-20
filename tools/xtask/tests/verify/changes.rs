// SPDX-License-Identifier: MIT OR Apache-2.0
//! The changed set and what it runs: nothing changed, the tool changed, the
//! workspace's build changed, a file outside every crate changed, and the two
//! answers outside a git repository.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, exits, run, tool_lines};

/// The notes of the stages that did not run, as `stage: why`.
fn skipped(err: &[String]) -> Vec<String> {
    err.iter()
        .filter_map(|line| line.strip_prefix("note: `"))
        .filter_map(|line| line.split_once("` did not run. "))
        .map(|(stage, why)| format!("{stage}: {why}"))
        .collect()
}

#[test]
fn with_nothing_changed_no_stage_runs_and_each_says_why() {
    let fake = Fake::clean().in_git("", "");

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        run.err.first().map(String::as_str),
        Some("note: the change against `main`, from `0123456789ab`, holds 0 path(s).")
    );
    let why = "Nothing changed against `main`.";
    assert_eq!(
        skipped(&run.err),
        [
            "rustfmt", "clippy", "rustdoc", "reuse", "map", "deny", "upstream", "nextest",
            "doctest"
        ]
        .map(|stage| format!("{stage}: {why}"))
    );
    assert_eq!(
        run.err.last().map(String::as_str),
        Some("note: `verify` ran 0 of 9 stage(s) in 0.00 s.")
    );
    assert!(
        !fake.ran("cargo fmt")
            && !fake.ran("cargo clippy")
            && !fake.ran("cargo doc")
            && !fake.ran("nextest")
            && !fake.ran("cargo test")
            && !fake.ran("reuse lint")
    );
}

/// A change to the tool runs its stages on its crate, and every test of it.
///
/// Scenario: in git, one source file of the tool is changed against `main`
/// and another is deleted.
///
/// Expected behavior:
/// - each stage that runs cargo is given `-p xtask`, and the licence stage
///   runs;
/// - nextest is given the crate and no narrower choice, so that every test
///   of the crate runs, and a crate that holds no test is no failure.
#[test]
fn a_change_to_the_tool_runs_its_stages_on_its_crate_and_every_test_of_it() {
    let fake = Fake::clean().in_git(
        "M\0tools/xtask/src/stages/format.rs\0D\0tools/xtask/src/old/gone.rs\0",
        "",
    );

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    for stage in [
        "cargo fmt -p xtask",
        "cargo clippy -p xtask",
        "cargo doc -p xtask",
        "cargo test --doc -p xtask",
    ] {
        assert!(fake.ran(stage), "{stage}");
    }
    assert_eq!(
        fake.lines("nextest run"),
        [
            "cargo nextest run -p xtask --no-tests warn --profile verify --tool-config-file xtask:/r/tools/xtask/nextest.toml --tool-config-file xtask-store:/r/target/xtask/nextest-store.toml --user-config-file none --cargo-message-format json"
        ]
    );
    assert!(fake.ran("reuse lint"));
}

#[test]
fn a_change_to_the_workspace_s_build_runs_every_crate() {
    let fake = Fake::clean().in_git("M\0Cargo.lock\0", "");

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(fake.ran("cargo nextest run --workspace --profile verify"));
    assert!(fake.ran("cargo test --doc --workspace"));
    assert!(!fake.ran("cargo clippy") && !fake.ran("reuse lint"));
}

#[test]
fn a_change_outside_every_crate_runs_the_licence_stage_alone_and_the_rest_say_why() {
    let fake = Fake::clean().in_git("M\0README.md\0M\0tools/AGENTS.md\0", "notes.md\0");

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.err.first().map(String::as_str),
        Some("note: the change against `main`, from `0123456789ab`, holds 3 path(s).")
    );
    assert!(fake.ran("reuse lint"));
    assert!(!fake.ran("cargo fmt") && !fake.ran("cargo clippy") && !fake.ran("cargo doc"));
    assert!(!fake.ran("nextest run") && !fake.ran("cargo test --doc"));
    let why = "The change touches no Rust crate and no file of the workspace's build.";
    assert_eq!(
        skipped(&run.err),
        [
            format!("rustfmt: {why}"),
            format!("clippy: {why}"),
            format!("rustdoc: {why}"),
            "map: The change touches no `Cargo.toml`, not `crates/map.toml`, and no example or bench."
                .to_owned(),
            "deny: The change touches no manifest, not `Cargo.lock` and not `deny.toml`."
                .to_owned(),
            "upstream: The change touches nothing under `upstream/` and no Rust or Python file."
                .to_owned(),
            format!("nextest: {why}"),
            format!("doctest: {why}"),
        ]
    );
}

#[test]
fn outside_a_git_repository_every_stage_runs_and_a_note_says_why() {
    let fake = Fake::clean();

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.err.first().map(String::as_str),
        Some(
            "note: `/r` is not in a git repository, so the changed set is unknown. Every stage runs."
        )
    );
    assert_eq!(skipped(&run.err), Vec::<String>::new());
    assert!(
        fake.ran("cargo fmt --all")
            && fake.ran("cargo clippy --workspace")
            && fake.ran("cargo doc --workspace")
            && fake.ran("reuse lint")
            && fake.ran("cargo nextest run --workspace")
            && fake.ran("cargo test --doc --workspace")
    );
}

#[test]
fn outside_a_git_repository_a_base_is_refused_with_the_fix() {
    let run = run("verify --base main", &Fake::clean());

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `git` failed: `--base main` asks for a comparison with git. `/r` is not in a git repository, so the changed set is unknown. — fix: Run `cargo xtask verify` without `--base` to run every stage, or run it in a git checkout."
        ]
    );
}

#[test]
fn a_base_that_names_no_commit_is_refused() {
    let fake = Fake::clean()
        .in_git("", "")
        .answering("quiet nope", exits(1, ""));

    let run = run("verify --base nope", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert!(
        tool_lines(&run.err)[0].starts_with("tool `git` failed: `--base nope` names no commit.")
    );
}

#[test]
fn without_git_on_the_path_every_stage_runs() {
    let fake = Fake::clean().answering("git rev-parse --show-toplevel", Answer::Missing);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(run.err[0].contains(
        "`git` was not found on `PATH`, so the changed set is unknown. Every stage runs."
    ));
    assert!(
        skipped(&run.err)
            .iter()
            .all(|line| line.ends_with("`--fast` runs the lints alone."))
    );
}
