// SPDX-License-Identifier: MIT OR Apache-2.0
//! The generated files: `cargo xtask gen` and `gen --check`, which run the
//! repository's own list of generators; what a generator's report becomes is
//! held on a stand-in list, over the fake machine.

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::r#gen::Generator;
use xtask::r#gen::command::{self, Mode};

use crate::fake::{Answer, Fake, exits, run};

/// A stand-in list: one generator, an example of a crate named `formats`.
const STAND_INS: &[Generator] = &[Generator {
    package: "formats",
    example: "schemas",
    mend: "Undo the change to the types that an older reader cannot read, then run `cargo xtask gen`",
}];

/// The stand-in's run, as `gen` starts it, before its mode.
const RUN: &str = "cargo run --quiet --message-format json -p formats --example schemas --";

/// The run of the repository's one generator, as `gen` starts it, before its mode.
const FORMATS: &str =
    "cargo run --quiet --message-format json -p importa-formats --example schemas --";

/// The run of the hubs' generator, as `gen` starts it, before its mode.
const HUBS: &str = "cargo run --quiet --message-format json -p xtask --example hubs --";

/// How `gen` starts the changelog's generator, an example of `xtask` too.
const CHANGELOG: &str = "cargo run --quiet --message-format json -p xtask --example changelog --";

/// `gen` runs each generator of the repository, and says what became of it.
///
/// Scenario: `gen` and `gen --check` each run on a machine where the generator of `importa-formats` and the two examples of `xtask`, the hubs' generator and the changelog's, find every file as they write it.
///
/// Expected behavior:
/// - each exits clean and prints no finding;
/// - `gen` starts each generator with no mode, and each one's note says that it wrote nothing;
/// - `gen --check` starts each with `--check`, and the notes say nothing of writing;
/// - each closes with the note that three generators ran, after one note for each, in the list's order, the two of `xtask` each named with its example.
#[test]
fn gen_runs_each_generator_of_the_repository_and_says_what_became_of_it() {
    let ran = |name: &str| {
        format!("note: `{name}` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).")
    };
    let wrote = " It wrote nothing: every file it generates was already what it writes.";
    for (line, wrote, checks) in [("gen", wrote, false), ("gen --check", "", true)] {
        let fake = Fake::clean()
            .answering(FORMATS, exits(0, ""))
            .answering(HUBS, exits(0, ""))
            .answering(CHANGELOG, exits(0, ""));

        let run = run(line, &fake);

        assert_eq!(run.exit, Exit::Clean, "{line}");
        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(
            run.err,
            [
                format!("{}{wrote}", ran("importa-formats")),
                format!("{}{wrote}", ran("xtask hubs")),
                format!("{}{wrote}", ran("xtask changelog")),
                "note: `gen` ran 3 generator(s) in 0.00 s.".to_owned()
            ]
        );
        assert!(fake.ran(FORMATS) && fake.ran(HUBS) && fake.ran(CHANGELOG));
        assert_eq!(
            fake.lines("--check").len(),
            if checks { 3 } else { 0 },
            "{line}"
        );
    }
}

/// A hub whose generated lines are stale is `[gen]` for `gen --check`, and `gen` names each hub it wrote.
///
/// Scenario: the hubs' generator names one stale hub under `--check`; then, with no mode, it reports that it wrote that hub.
///
/// Expected behavior:
/// - `gen --check` exits with one `[gen]` finding at the hub's first line, which names the generator `xtask hubs` and the command that mends it;
/// - `gen` exits clean, and the note of `xtask hubs` names the hub that it wrote.
#[test]
fn a_stale_hub_is_gen_s_finding_and_gen_names_each_hub_it_wrote() {
    let stale = Fake::clean().answering(
        &format!("{HUBS} --check"),
        exits(1, "stale crates/AGENTS.md\n"),
    );
    let wrote = Fake::clean().answering(HUBS, exits(0, "wrote crates/AGENTS.md\n"));

    let checked = run("gen --check", &stale);
    let written = run("gen", &wrote);

    assert_eq!(checked.exit, Exit::Findings);
    assert_eq!(
        checked.out,
        [
            "[gen] crates/AGENTS.md:1: The file is not what the generator `xtask hubs` writes from the sources as they stand. — fix: Run `cargo xtask gen`, and commit what it writes."
        ]
    );
    assert_eq!(written.exit, Exit::Clean);
    assert_eq!(
        written.err.get(1).map(String::as_str),
        Some(
            "note: `xtask hubs` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It wrote `crates/AGENTS.md`."
        )
    );
}

/// `gen --check` finds a stale file, and names the command that mends it.
///
/// Scenario: the stand-in generator `formats` runs in the mode that checks, on a machine where it exits 1 and prints `stale crates/formats/schemas/output.v1.json`.
///
/// Expected behavior:
/// - the outcome's exit is that of findings;
/// - its one finding is exactly the line below: `[gen]` at line 1 of the stale file, with the fix to run `cargo xtask gen` and commit what it writes;
/// - 1 generator ran, with 1 finding and no file written.
#[test]
fn gen_check_finds_a_stale_file_and_names_the_command_that_mends_it() {
    let fake = Fake::clean().answering(
        &format!("{RUN} --check"),
        exits(1, "stale crates/formats/schemas/output.v1.json\n"),
    );

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, ran) = command::run(STAND_INS, &context, &fake, Mode::Check);

    assert_eq!(outcome.exit(), Exit::Findings);
    let lines: Vec<String> = outcome.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[gen] crates/formats/schemas/output.v1.json:1: The file is not what the generator `formats` writes from the sources as they stand. — fix: Run `cargo xtask gen`, and commit what it writes."
        ]
    );
    assert_eq!((ran.len(), ran[0].findings, ran[0].wrote.len()), (1, 1, 0));
}

/// `gen` writes, and names each file it wrote.
///
/// Scenario: the stand-in generator `formats` runs in the mode that writes, on a machine where it exits 0 and prints `wrote crates/formats/schemas/output.v1.json`.
///
/// Expected behavior:
/// - the outcome's exit is clean;
/// - what became of the generator names it `formats`, and names that one file as written;
/// - the generator was started, and with no `--check`.
#[test]
fn gen_writes_and_names_each_file_it_wrote() {
    let fake = Fake::clean().answering(
        RUN,
        exits(0, "wrote crates/formats/schemas/output.v1.json\n"),
    );

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, ran) = command::run(STAND_INS, &context, &fake, Mode::Write);

    assert_eq!(outcome.exit(), Exit::Clean);
    assert_eq!(ran[0].generator, "formats");
    assert_eq!(ran[0].wrote, ["crates/formats/schemas/output.v1.json"]);
    assert!(fake.ran(RUN) && !fake.ran("--check"));
}

/// A change that a generator refuses is `OUT-003`, and `gen` names no file as written.
///
/// Scenario: the stand-in generator `formats` runs in the mode that writes, on a machine where it exits 1 and prints a `break` of `crates/formats/schemas/output.v1.json`, whose sentence says that the field `note` is removed.
///
/// Expected behavior:
/// - the outcome's exit is that of findings;
/// - its first finding is `OUT-003`, and its fix opens with the generator's own mend, `Undo the change`;
/// - what became of the generator names no file as written.
#[test]
fn a_change_that_a_generator_refuses_is_out_003_and_gen_names_no_file_as_written() {
    let fake = Fake::clean().answering(
        RUN,
        exits(
            1,
            "break crates/formats/schemas/output.v1.json: the shape: the field `note` is removed.\n",
        ),
    );

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, ran) = command::run(STAND_INS, &context, &fake, Mode::Write);

    assert_eq!(outcome.exit(), Exit::Findings);
    assert_eq!(outcome.findings[0].lint, "OUT-003");
    assert!(outcome.findings[0].fix.starts_with("Undo the change"));
    assert_eq!(ran[0].wrote, Vec::<String>::new());
}

/// What cargo printed for a generator that does not build, cut to the fields
/// that are read.
const UNBUILT: &str = r#"{"reason":"compiler-message","target":{"src_path":"/r/crates/formats/examples/schemas.rs"},"message":{"level":"error","code":{"code":"E0425"},"message":"cannot find value `x` in this scope","spans":[{"file_name":"crates/formats/examples/schemas.rs","line_start":9,"is_primary":true}],"children":[]}}"#;

/// A generator that does not build is the compiler's finding, and no failed tool.
///
/// Scenario: the stand-in generator `formats` runs in the mode that checks, on a machine where cargo exits 101 and prints `UNBUILT`: what cargo printed for a generator that does not build, the error `E0425` at line 9 of `crates/formats/examples/schemas.rs`.
///
/// Expected behavior:
/// - the one finding is exactly the line below: `[E0425]` at that line, with the fix to read `rustc --explain E0425`;
/// - no tool is reported as failed.
#[test]
fn a_generator_that_does_not_build_is_the_compiler_s_finding_and_no_failed_tool() {
    let fake = Fake::clean().answering(RUN, exits(101, UNBUILT));

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, _) = command::run(STAND_INS, &context, &fake, Mode::Check);

    let lines: Vec<String> = outcome.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[E0425] crates/formats/examples/schemas.rs:9: Cannot find value `x` in this scope. — fix: Read `rustc --explain E0425`, and change the code as it says."
        ]
    );
    assert_eq!(outcome.failures, []);
}

/// A generator that fails without a line of its report is its own failed tool.
///
/// Scenario: the stand-in generator `formats` runs in the mode that checks, on a machine where cargo exits 101, prints nothing on standard output, and `error: a planted fault` on standard error.
///
/// Expected behavior:
/// - the outcome's exit is that of a failed tool;
/// - what became of the generator counts no finding and 1 failed tool;
/// - the failure's line opens ``tool `formats` failed: `cargo run` ended with code 101 and reported no finding. It printed: error: a planted fault.``.
#[test]
fn a_generator_that_fails_without_a_line_is_its_failed_tool() {
    let broken = Answer::Exits(101, String::new(), "error: a planted fault\n".to_owned());
    let fake = Fake::clean().answering(RUN, broken);

    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let (outcome, ran) = command::run(STAND_INS, &context, &fake, Mode::Check);

    assert_eq!(outcome.exit(), Exit::ToolFailed);
    assert_eq!((ran[0].findings, ran[0].failures), (0, 1));
    assert!(outcome.failures[0].to_string().starts_with(
        "tool `formats` failed: `cargo run` ended with code 101 and reported no finding. It printed: error: a planted fault."
    ));
}
