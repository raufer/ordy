// SPDX-License-Identifier: MIT OR Apache-2.0
//! The contract: the exit codes, the one format of a finding, a failed tool,
//! `doctor`, and a stage that a later change adds. The fake machine is
//! outside a git repository here, so every stage runs, and six stages are
//! each given a fault that they must find.
//! How a tool that failed is named is in `contract/tool_failure.rs`, and
//! what a file that does not parse becomes in `contract/unparsed.rs`.

mod tool_failure;
mod unparsed;

use xtask::context::Context;
use xtask::finding::{Exit, Finding, Outcome};
use xtask::render::Format;
use xtask::stage::{Kind, Scope, Stage};
use xtask::stages::graph::Graph;
use xtask::system::System;

use crate::changes::stage_names;
use crate::fake::{Answer, Fake, MANIFEST, exits, heads, manifest, metadata, run, tool_lines};

/// `verify` on a clean tree exits zero, prints no finding, and runs every
/// stage of the list.
///
/// Scenario: the clean machine, outside a git repository, so that every
/// stage runs. The count of stages is the length of the list itself.
///
/// Expected behavior:
/// - it exits clean and prints nothing on standard output;
/// - every line on standard error is a note;
/// - one note counts as many stages that ran as the list holds, of as many.
#[test]
fn verify_on_a_clean_tree_exits_zero_and_prints_no_finding() {
    let fake = Fake::clean();

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, Vec::<String>::new());
    assert!(run.err.iter().all(|line| line.starts_with("note: ")));
    let count = stage_names()
        .expect("the clean machine answers cargo")
        .len();
    assert!(run.err.contains(&format!(
        "note: `verify` ran {count} of {count} stage(s) in 0.00 s."
    )));
}

const CLIPPY: &str = r#"{"reason":"compiler-message","target":{"src_path":"/r/tools/xtask/src/lib.rs"},"message":{"level":"error","code":{"code":"clippy::map_identity"},"message":"unnecessary map of the identity function","spans":[{"file_name":"tools/xtask/src/lib.rs","line_start":11,"is_primary":true}],"children":[{"level":"help","message":"remove the call to `map`","spans":[]}]}}"#;
const RUSTDOC: &str = r#"{"reason":"compiler-message","target":{},"message":{"level":"error","code":{"code":"rustdoc::broken_intra_doc_links"},"message":"unresolved link to `Nope`","spans":[{"file_name":"tools/xtask/src/stage.rs","line_start":4,"is_primary":true}],"children":[]}}"#;
const NEXTEST_REPORT: &str = r#"<testsuite><testcase name="tests::fails" classname="xtask"><failure message="panicked">thread 'tests::fails' (7) panicked at tools/xtask/src/finding.rs:27:9:
assertion failed: false</failure></testcase></testsuite>"#;

fn faulty() -> Fake {
    Fake::clean()
        .answering(
            "cargo fmt",
            exits(1, "Diff in /r/tools/xtask/src/main.rs:3:\n-a\n+b\n"),
        )
        .answering("cargo clippy", exits(101, CLIPPY))
        .answering("cargo doc", exits(101, RUSTDOC))
        .answering(
            "reuse lint",
            exits(1, "/r/tools/xtask/src/planted.rs: no license identifier\n"),
        )
        .answering("nextest run", exits(100, ""))
        .with_file("/r/target/nextest/verify/junit.xml", NEXTEST_REPORT)
        .answering(
            "cargo test --doc",
            exits(
                101,
                "---- tools/xtask/src/finding.rs - finding::Finding::new (line 33) stdout ----\n",
            ),
        )
}

/// A fault in each of six stages exits 1, with one line each in the one format.
///
/// Scenario: `verify` runs on the machine of `faulty`, where six tools each report one fault in the tool's own crate: the formatter a change at line 3 of `src/main.rs`, Clippy `clippy::map_identity` at line 11 of `src/lib.rs`, the documentation build a broken link at line 4 of `src/stage.rs`, `reuse lint` a file with no licence, nextest a test that panicked at line 27 of `src/finding.rs`, and the doc tests a failed example at line 33 of that file. No other stage of the list is given a fault.
///
/// Expected behavior:
/// - it exits 1;
/// - standard output holds six findings in this order, by path and then by line, each under its tool's own id: `[nextest]`, `[doctest]`, `[clippy::map_identity]`, `[rustfmt]`, `[reuse]` and `[rustdoc::broken_intra_doc_links]`;
/// - every line carries ` — fix: `, and its fix opens with a capital and ends with a full stop;
/// - no tool is reported as failed.
#[test]
fn a_fault_in_each_of_six_stages_exits_one_with_one_line_each_in_the_format() {
    let run = run("verify", &faulty());

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[nextest] tools/xtask/src/finding.rs:27",
            "[doctest] tools/xtask/src/finding.rs:33",
            "[clippy::map_identity] tools/xtask/src/lib.rs:11",
            "[rustfmt] tools/xtask/src/main.rs:3",
            "[reuse] tools/xtask/src/planted.rs:1",
            "[rustdoc::broken_intra_doc_links] tools/xtask/src/stage.rs:4",
        ]
    );
    for line in &run.out {
        let (_, fix) = line
            .split_once(" — fix: ")
            .expect("every finding carries its fix");
        assert!(
            fix.ends_with('.') && fix.starts_with(char::is_uppercase),
            "{line}"
        );
    }
    assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
}

/// A missing tool alone exits 2, and names the tool.
///
/// Scenario: `verify` runs on a machine where `uvx`, the program that starts `reuse lint`, is not found, and no other tool finds anything.
///
/// Expected behavior:
/// - it exits 2, and prints no finding;
/// - the one line of a failed tool is exactly the one below: `uvx` was not found on `PATH`, with the fix to install `uv` at its pin, 0.13.6.
#[test]
fn a_missing_tool_alone_exits_two_and_names_the_tool() {
    let fake = Fake::clean().answering("reuse lint", Answer::Missing);

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `uvx` failed: The program `uvx` was not found on `PATH`. — fix: Install `uv` 0.13.6, which brings `uvx`, and put it on `PATH`."
        ]
    );
}

/// A finding and a broken tool exit 1, and both are reported.
///
/// Scenario: `verify` runs on a machine where the formatter reports a change at line 3 of `tools/xtask/src/main.rs`, and cargo answers that it has no command `nextest`.
///
/// Expected behavior:
/// - it exits 1: the finding outranks the failed tool;
/// - standard output holds the one finding, `[rustfmt] tools/xtask/src/main.rs:3`;
/// - standard error holds one line of a failed tool, which opens ``tool `cargo-nextest` failed:``.
#[test]
fn a_finding_and_a_broken_tool_exit_one_and_both_are_reported() {
    let broken = Answer::Exits(
        101,
        String::new(),
        "error: no such command: `nextest`\n".to_owned(),
    );
    let fake = Fake::clean()
        .answering(
            "cargo fmt",
            exits(1, "Diff in /r/tools/xtask/src/main.rs:3:\n"),
        )
        .answering("nextest run", broken);

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[rustfmt] tools/xtask/src/main.rs:3"]);
    let lines = tool_lines(&run.err);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("tool `cargo-nextest` failed:"));
}

/// `--fast` runs the lints alone, and `--tests` runs the tests alone.
///
/// Scenario: `verify --fast` and `verify --tests` each run on a clean machine of their own.
///
/// Expected behavior:
/// - each exits clean;
/// - under `--fast`, Clippy and `reuse lint` are started, and neither nextest nor the doc tests;
/// - under `--tests`, nextest and the doc tests are started, and neither Clippy nor `reuse lint`.
#[test]
fn fast_runs_the_lints_alone_and_tests_runs_the_tests_alone() {
    let fake = Fake::clean();
    assert_eq!(run("verify --fast", &fake).exit, Exit::Clean);
    assert!(fake.ran("cargo clippy") && fake.ran("reuse lint"));
    assert!(!fake.ran("nextest run") && !fake.ran("cargo test --doc"));

    let fake = Fake::clean();
    assert_eq!(run("verify --tests", &fake).exit, Exit::Clean);
    assert!(!fake.ran("cargo clippy") && !fake.ran("reuse lint"));
    assert!(fake.ran("nextest run") && fake.ran("cargo test --doc"));
}

/// `--format json` renders the same findings, one object a line.
///
/// Scenario: `verify --format json` runs on the machine of `faulty`, where six tools each report one fault.
///
/// Expected behavior:
/// - it exits 1;
/// - standard output holds 6 lines;
/// - the first line reads as JSON, and its `lint` is `nextest` and its `line` 27;
/// - every line reads as JSON, and the six give exactly the lints, the paths and the lines below, in that order: those of the six findings of `faulty`, as the text format orders them;
/// - every line is one object of five fields, `fix`, `line`, `lint`, `message` and `path`.
#[test]
fn json_renders_the_same_findings_one_object_a_line() {
    let run = run("verify --format json", &faulty());

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out.len(), 6);
    let first: serde_json::Value = serde_json::from_str(&run.out[0]).expect("each line is JSON");
    assert_eq!(first["lint"], "nextest");
    assert_eq!(first["line"], 27);
    let objects: Vec<serde_json::Value> = run
        .out
        .iter()
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect();
    let places: Vec<(&str, &str, u64)> = objects
        .iter()
        .map(|object| {
            (
                object["lint"].as_str().unwrap_or_default(),
                object["path"].as_str().unwrap_or_default(),
                object["line"].as_u64().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        places,
        [
            ("nextest", "tools/xtask/src/finding.rs", 27),
            ("doctest", "tools/xtask/src/finding.rs", 33),
            ("clippy::map_identity", "tools/xtask/src/lib.rs", 11),
            ("rustfmt", "tools/xtask/src/main.rs", 3),
            ("reuse", "tools/xtask/src/planted.rs", 1),
            (
                "rustdoc::broken_intra_doc_links",
                "tools/xtask/src/stage.rs",
                4
            ),
        ]
    );
    for object in &objects {
        let fields: Vec<&str> = object
            .as_object()
            .expect("each line is one object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            fields,
            ["fix", "line", "lint", "message", "path"],
            "{object}"
        );
    }
}

/// A command line that cannot be read exits 2, with the usage.
///
/// Scenario: `verify --slow` runs on the clean machine; `verify` takes no argument `--slow`.
///
/// Expected behavior:
/// - it exits 2;
/// - standard error holds one line of a failed tool;
/// - its first line is exactly the one below: `xtask` failed, the sentence `` `verify` takes no argument `--slow`. ``, and the usage as its fix, whole: the commands of its first sentence, each with its options, the sentence that names the commands that the workflows run, `plan`, `listed`, `verdict`, `drift` and `scanned`, and the maintainer's, `release`, the sentence on `land`, and the sentence on `explain`.
#[test]
fn a_command_line_that_cannot_be_read_exits_two_with_the_usage() {
    let run = run("verify --slow", &Fake::clean());

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(tool_lines(&run.err).len(), 1);
    assert_eq!(
        run.err[0],
        "tool `xtask` failed: `verify` takes no argument `--slow`. — fix: Run `cargo xtask verify [--fast | --tests] [--all] [--base REF] [--format text|json|github]`, `cargo xtask gen [--check] [--format text|json|github]`, `cargo xtask doctor [--format text|json|github]`, `cargo xtask hook stop|shell|edit|start --host claude` or `cargo xtask semantic [--calibrate] [--base REF] [--format text|json|github]`. The workflows run `cargo xtask plan`, `cargo xtask listed`, `cargo xtask verdict`, `cargo xtask drift` and `cargo xtask scanned`, and a maintainer `cargo xtask release`. `cargo xtask land [--check] NUMBER` judges a pull request and lands it. `cargo xtask explain LINT-ID` prints what a lint holds, where its rule is stated and how its findings are mended."
    );
}

/// `doctor` exits 0 when every tool is as pinned.
///
/// Scenario: `doctor` runs on the clean machine, where each tool reports the version that its pin states.
///
/// Expected behavior:
/// - it exits clean;
/// - it prints no finding.
#[test]
fn doctor_exits_zero_when_every_tool_is_as_pinned() {
    let run = run("doctor", &Fake::clean());

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, Vec::<String>::new());
}

/// `doctor` finds a changed pin at its line, with the fix.
///
/// Scenario: `doctor` runs on a machine where the tool's manifest pins `uv` at 0.13.5, on line 6, and `uv --version` reports 0.13.6.
///
/// Expected behavior:
/// - it exits 1;
/// - its one finding is exactly the line below: `[PIN-001]` at line 6 of `tools/xtask/Cargo.toml`, with both versions and the two ways to mend it: install `uv` at its pin, or move the pin.
#[test]
fn doctor_finds_a_changed_pin_at_its_line_with_the_fix() {
    let fake = Fake::clean()
        .answering("cargo metadata", exits(0, &metadata("0.13.5")))
        .with_file(MANIFEST, &manifest("0.13.5"));

    let run = run("doctor", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[PIN-001] tools/xtask/Cargo.toml:6: `uv --version` reports 0.13.6, and the pin is 0.13.5. — fix: Install `uv` 0.13.5, and put it on `PATH`. Or set the pin to 0.13.6 in the change that moves the tool to it."
        ]
    );
}

/// `doctor` exits 2 when a pinned tool is missing.
///
/// Scenario: `doctor` runs on a machine where `cargo nextest --version` cannot start: its program is not found.
///
/// Expected behavior:
/// - it exits 2;
/// - standard error holds one line of a failed tool, and its first line opens ``tool `cargo-nextest` failed:``.
#[test]
fn doctor_exits_two_when_a_pinned_tool_is_missing() {
    let fake = Fake::clean().answering("nextest --version", Answer::Missing);

    let run = run("doctor", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(tool_lines(&run.err).len(), 1);
    assert!(run.err[0].starts_with("tool `cargo-nextest` failed:"));
}

/// A stage that a later change might add: it plants one finding.
struct Planted(&'static str);

impl Stage for Planted {
    fn name(&self) -> &'static str {
        self.0
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn run(&self, _context: &Context, _system: &dyn System) -> Outcome {
        Outcome::found(vec![Finding::new(
            "FAKE-001",
            "crates/planted.rs",
            3,
            "a planted fault was found",
            "remove the planted fault",
        )])
    }
}

/// A stage registered beside the standard ones is run and reported.
///
/// Scenario: on the clean machine, `verify` runs the standard stages and one more after them, `planted`, a lint that returns one finding of `FAKE-001` at line 3 of `crates/planted.rs`.
///
/// Expected behavior:
/// - the run's exit is that of findings;
/// - standard output is exactly that finding's line, ``[FAKE-001] crates/planted.rs:3: A planted fault was found. — fix: Remove the planted fault.``;
/// - standard error holds the note that `planted` ran.
#[test]
fn a_stage_registered_beside_the_standard_ones_is_run_and_reported() {
    let fake = Fake::clean();
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let mut stages = xtask::stages::standard(&Graph::read(&context, &fake));
    stages.push(Box::new(Planted("planted")));
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let exit = xtask::verify(
        &stages,
        Scope::All,
        Format::Text,
        &context,
        &fake,
        &mut out,
        &mut err,
    );

    assert_eq!(exit, Exit::Findings);
    assert_eq!(
        String::from_utf8_lossy(&out),
        "[FAKE-001] crates/planted.rs:3: A planted fault was found. — fix: Remove the planted fault.\n"
    );
    assert!(String::from_utf8_lossy(&err).contains("note: `planted` ran in"));
}

/// A finding that two stages report is printed once, and counted once.
///
/// Scenario: `verify` runs two stages and no other, `first` and then `second`, which each return the same finding.
///
/// Expected behavior:
/// - the run's exit is that of findings;
/// - standard output holds 1 line;
/// - the note of `first` counts 1 finding, and the note of `second` counts 0.
#[test]
fn a_finding_that_two_stages_report_is_printed_once_and_counted_once() {
    let fake = Fake::clean();
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let stages: Vec<Box<dyn Stage>> = vec![Box::new(Planted("first")), Box::new(Planted("second"))];
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let exit = xtask::verify(
        &stages,
        Scope::All,
        Format::Text,
        &context,
        &fake,
        &mut out,
        &mut err,
    );

    assert_eq!(exit, Exit::Findings);
    assert_eq!(String::from_utf8_lossy(&out).lines().count(), 1);
    let err = String::from_utf8_lossy(&err);
    assert!(err.contains("note: `first` ran in 0.00 s, with 1 finding(s) and 0 failed tool(s)."));
    assert!(err.contains("note: `second` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s)."));
}
