// SPDX-License-Identifier: MIT OR Apache-2.0
//! The generated files: `cargo xtask gen` and `gen --check`. The repository's
//! own list of generators is empty, so the command runs none; what a
//! generator's report becomes is held on a stand-in list, over the fake
//! machine.

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::r#gen::Generator;
use xtask::r#gen::command::{self, Mode};

use crate::fake::{Answer, Fake, exits, run};

/// A stand-in list: one generator, an example of a crate named `formats`.
const STAND_INS: &[Generator] = &[Generator {
    package: "formats",
    example: "schemas",
    mend: "Undo the change to the types that an older client cannot read, then run `cargo xtask gen`",
}];

/// The stand-in's run, as `gen` starts it, before its mode.
const RUN: &str = "cargo run --quiet --message-format json -p formats --example schemas --";

#[test]
fn gen_with_no_generator_runs_none_and_says_so() {
    for line in ["gen", "gen --check"] {
        let fake = Fake::clean();

        let run = run(line, &fake);

        assert_eq!(run.exit, Exit::Clean, "{line}");
        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(run.err, ["note: `gen` ran 0 generator(s) in 0.00 s."]);
        assert!(!fake.ran("--example"));
    }
}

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

#[test]
fn gen_refuses_a_change_an_older_client_could_not_read_and_writes_nothing() {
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
