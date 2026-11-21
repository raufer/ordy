// SPDX-License-Identifier: MIT OR Apache-2.0
//! The changed set and what it runs: nothing changed, the tool changed, the
//! workspace's build changed, a file outside every crate changed, and the two
//! answers outside a git repository.

use xtask::changed::{self, Base};
use xtask::context::Context;
use xtask::finding::{Exit, ToolFailure};
use xtask::stage::Decision;
use xtask::stages::graph::Graph;

use crate::fake::{Answer, Fake, exits, run, tool_lines};

/// The notes of the stages that did not run, as `stage: why`.
fn skipped(err: &[String]) -> Vec<String> {
    err.iter()
        .filter_map(|line| line.strip_prefix("note: `"))
        .filter_map(|line| line.split_once("` did not run. "))
        .map(|(stage, why)| format!("{stage}: {why}"))
        .collect()
}

/// What each stage of `verify` decides for the change that `fake` is in: its
/// name and its decision, in the order of the list that `stages::standard`
/// returns. A test that counts or names the stages reads them here, so that
/// a stage added to the list edits no test. The failure is that of a machine
/// which does not answer cargo or git.
pub(crate) fn decided(fake: &Fake) -> Result<Vec<(String, Decision)>, ToolFailure> {
    let mut context = Context::load(fake)?;
    context.change = changed::read(fake, &context.root, &Base::Default)?;
    Ok(xtask::stages::standard(&Graph::read(&context, fake))
        .iter()
        .map(|stage| (stage.name().to_owned(), stage.decide(&context)))
        .collect())
}

/// The name of each stage of `verify`, in the order of the list.
pub(crate) fn stage_names() -> Result<Vec<String>, ToolFailure> {
    let stages = decided(&Fake::clean())?;
    Ok(stages.into_iter().map(|(stage, _)| stage).collect())
}

/// With nothing changed, no stage runs, and each says why.
///
/// Scenario: in git, the change against `main` holds no path, and `verify`
/// runs. The stages are those of the list, read from the list itself.
///
/// Expected behavior:
/// - it exits clean, prints no finding and starts no tool;
/// - every stage of the list has its note, in the order of the list, and
///   each says that nothing changed against `main`;
/// - the last note counts no stage that ran, of as many as the list holds.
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
    let stages = stage_names().expect("the clean machine answers cargo");
    let why = "Nothing changed against `main`.";
    assert_eq!(
        skipped(&run.err),
        stages
            .iter()
            .map(|stage| format!("{stage}: {why}"))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        run.err.last(),
        Some(&format!(
            "note: `verify` ran 0 of {} stage(s) in 0.00 s.",
            stages.len()
        ))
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
/// and another is deleted; a commit of the branch answers for the tool's
/// hub, which the deleted file would else owe.
///
/// Expected behavior:
/// - each stage that runs cargo is given `-p xtask`, and the licence stage
///   runs;
/// - nextest is given the crate and no narrower choice, so that every test
///   of the crate runs, and a crate that holds no test is no failure.
#[test]
fn a_change_to_the_tool_runs_its_stages_on_its_crate_and_every_test_of_it() {
    let fake = Fake::clean()
        .in_git(
            "M\0tools/xtask/src/stages/format.rs\0D\0tools/xtask/src/old/gone.rs\0",
            "",
        )
        .answering(
            "trailers:key=Guides-Ack",
            exits(
                0,
                "Guides-Ack: tools/xtask/AGENTS.md, no rule of the hub names the file\n",
            ),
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

/// A change to the workspace's build runs every crate.
///
/// Scenario: in git, `Cargo.lock` is the one path changed against `main`, and `verify --tests` runs.
///
/// Expected behavior:
/// - it exits clean;
/// - nextest and the doc tests are each started over the whole workspace, with `--workspace`;
/// - neither Clippy nor `reuse lint` is started, under `--tests`.
#[test]
fn a_change_to_the_workspace_s_build_runs_every_crate() {
    let fake = Fake::clean().in_git("M\0Cargo.lock\0", "");

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(fake.ran("cargo nextest run --workspace --profile verify"));
    assert!(fake.ran("cargo test --doc --workspace"));
    assert!(!fake.ran("cargo clippy") && !fake.ran("reuse lint"));
}

/// A change outside every crate: two documents changed against `main`, and
/// one untracked.
fn outside_every_crate() -> Fake {
    Fake::clean().in_git("M\0README.md\0M\0tools/AGENTS.md\0", "notes.md\0")
}

/// A change outside every crate runs the licence stage, and each stage that
/// does not run says why.
///
/// Scenario: in git, two documents are changed against `main` and one is
/// untracked; no file of a crate or of the workspace's build is touched.
/// `verify` runs. What each stage of the list decides for that change is
/// read from the list itself.
///
/// Expected behavior:
/// - it exits clean, and the first note counts the three paths;
/// - the licence stage runs, and no stage that runs cargo starts its tool;
/// - each stage of the list that decides not to run has its note, in the
///   order of the list, with the reason that the stage itself gives;
/// - each of the five stages that run cargo says that the change touches no
///   crate and no file of the workspace's build;
/// - the licence stage has no such note.
#[test]
fn a_change_outside_every_crate_runs_the_licence_stage_alone_and_the_rest_say_why() {
    let fake = outside_every_crate();

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.err.first().map(String::as_str),
        Some("note: the change against `main`, from `0123456789ab`, holds 3 path(s).")
    );
    assert!(fake.ran("reuse lint"));
    assert!(!fake.ran("cargo fmt") && !fake.ran("cargo clippy") && !fake.ran("cargo doc"));
    assert!(!fake.ran("nextest run") && !fake.ran("cargo test --doc"));
    let said = skipped(&run.err);
    let declined: Vec<String> = decided(&outside_every_crate())
        .expect("the machine answers cargo and git")
        .into_iter()
        .filter_map(|(stage, decision)| match decision {
            Decision::Run => None,
            Decision::Skip(why) => Some(format!("{stage}: {why}")),
        })
        .collect();
    assert_eq!(said, declined);
    let why = "The change touches no Rust crate and no file of the workspace's build.";
    for stage in ["rustfmt", "clippy", "rustdoc", "nextest", "doctest"] {
        assert!(said.contains(&format!("{stage}: {why}")), "{stage}");
    }
    assert!(!said.iter().any(|line| line.starts_with("reuse: ")));
}

/// Outside a git repository every stage runs, and a note says why.
///
/// Scenario: `verify` runs on the clean machine, where git answers that `/r` is in no repository.
///
/// Expected behavior:
/// - it exits clean;
/// - the first note is ``note: `/r` is not in a git repository, so the changed set is unknown. Every stage runs.``;
/// - no stage has a note that it did not run;
/// - the formatter, Clippy, the documentation build, `reuse lint`, nextest and the doc tests are each started, the five that cargo starts over the whole workspace.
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

/// Outside a git repository a base is refused, with the fix.
///
/// Scenario: `verify --base main` runs on the clean machine, where git answers that `/r` is in no repository.
///
/// Expected behavior:
/// - it exits 2;
/// - the one line of a failed tool is exactly the one below: `git` failed, since `--base main` asks for a comparison and `/r` is in no repository, with the fix to run without `--base` or in a git checkout.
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

/// A base that names no commit is refused.
///
/// Scenario: in git, where `nope` names no commit, `verify --base nope` runs.
///
/// Expected behavior:
/// - it exits 2;
/// - the first line of a failed tool opens ``tool `git` failed: `--base nope` names no commit.``.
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

/// Without git on the `PATH`, every stage runs.
///
/// Scenario: `verify` runs on a machine where the program `git` is not found. The count of stages is the length of the list itself.
///
/// Expected behavior:
/// - it exits clean;
/// - the first note holds the sentences `` `git` was not found on `PATH`, so the changed set is unknown. Every stage runs. ``;
/// - no stage has a note that it did not run;
/// - the last note counts as many stages that ran as the list holds, of as many.
#[test]
fn without_git_on_the_path_every_stage_runs() {
    let fake = Fake::clean().answering("git rev-parse --show-toplevel", Answer::Missing);

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(run.err[0].contains(
        "`git` was not found on `PATH`, so the changed set is unknown. Every stage runs."
    ));
    assert_eq!(skipped(&run.err), Vec::<String>::new());
    let count = stage_names()
        .expect("the clean machine answers cargo")
        .len();
    assert_eq!(
        run.err.last(),
        Some(&format!(
            "note: `verify` ran {count} of {count} stage(s) in 0.00 s."
        ))
    );
}
