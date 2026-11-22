// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas`, on the fake machine: its place among the stages,
//! when it runs, a break written into the source and the committed schema
//! alike, replayed from a real run, a schema that a change adds, and a
//! machine outside git.

use xtask::changed::Base;
use xtask::context::Context;
use xtask::finding::{Exit, Outcome, ToolFailure};
use xtask::r#gen::GENERATORS;
use xtask::r#gen::stage::{self, Schemas};
use xtask::stage::{Decision, Stage};

use crate::changes::stage_names;
use crate::fake::{Answer, Fake, NOT_A_REPOSITORY, exits};

/// Returns what the stage decides and finds on `fake`, measured against its base.
fn judged(fake: &Fake) -> Result<(Decision, Outcome), ToolFailure> {
    let mut context = Context::load(fake)?;
    context.measure(fake, &Base::Default)?;

    Ok((
        Schemas.decide(&context),
        stage::run(GENERATORS, &context, fake),
    ))
}

/// The stage `schemas` is in the list once, after the changelog and before the tests.
///
/// Scenario: the names of the stages of `verify` are read from the list, in its order.
///
/// Expected behavior:
/// - `changelog`, `schemas` and `nextest` are each in the list once;
/// - `schemas` comes directly after `changelog`, and before `nextest`, the first of the stages that run tests.
#[test]
fn the_stage_schemas_stands_after_the_changelog_and_before_the_tests() {
    let stages = stage_names().expect("the clean machine answers cargo");

    let at = |name: &str| -> Vec<usize> {
        stages
            .iter()
            .enumerate()
            .filter(|(_, stage)| *stage == name)
            .map(|(index, _)| index)
            .collect()
    };
    let (changelog, schemas, nextest) = (at("changelog"), at("schemas"), at("nextest"));
    assert_eq!((changelog.len(), schemas.len(), nextest.len()), (1, 1, 1));
    assert!(
        changelog[0] + 1 == schemas[0] && schemas[0] < nextest[0],
        "{stages:?}"
    );
}

/// A change that touches no committed schema does not run the stage, which says why.
///
/// Scenario: the change alters `crates/formats/src/output/schema.rs` alone, the source of the schemas and no committed schema.
///
/// Expected behavior:
/// - the stage does not run, and its note says that the change touches no committed schema;
/// - asked to judge all the same, it starts no program and finds nothing.
#[test]
fn a_change_that_touches_no_committed_schema_does_not_run_the_stage_which_says_why() {
    let fake = Fake::clean().in_git("M\0crates/formats/src/output/schema.rs\0", "");

    let (decided, found) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(
        decided,
        Decision::Skip("The change touches no committed schema.".to_owned())
    );
    assert!(!fake.ran("--against") && !fake.ran("git ls-tree"));
    assert_eq!(found, Outcome::default());
}

/// A schema that the change adds is held to no base.
///
/// Scenario: the change adds `crates/formats/schemas/output.v2.json`, beside the first version, which it leaves as it was; git's listing of the base names no such file.
///
/// Expected behavior:
/// - the stage runs, since the change touches a committed schema;
/// - it asks git which of the paths the base holds, reads none of them, and runs no generator;
/// - it finds nothing.
#[test]
fn a_schema_that_the_change_adds_is_held_to_no_base() {
    let fake = Fake::clean()
        .in_git("A\0crates/formats/schemas/output.v2.json\0", "")
        .answering("git ls-tree -z --name-only", exits(0, ""));

    let (decided, found) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(decided, Decision::Run);
    assert_eq!(
        fake.lines("git ls-tree"),
        ["git ls-tree -z --name-only 0123456789ab -- crates/formats/schemas/output.v2.json"]
    );
    assert!(!fake.ran("git show") && !fake.ran("--against"));
    assert_eq!(found, Outcome::default());
}

/// A schema that the change removes is not judged: a reader of it is the changelog's to answer for.
///
/// Scenario: the change removes `crates/formats/schemas/output.v1.json`, and alters nothing else.
///
/// Expected behavior:
/// - the stage runs, since the change touches a committed schema;
/// - it asks git nothing of the base, runs no generator, and finds nothing.
#[test]
fn a_schema_that_the_change_removes_is_not_judged() {
    let fake = Fake::clean().in_git("D\0crates/formats/schemas/output.v1.json\0", "");

    let (decided, found) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(decided, Decision::Run);
    assert!(!fake.ran("git ls-tree") && !fake.ran("git show") && !fake.ran("--against"));
    assert_eq!(found, Outcome::default());
}

/// Outside a git repository the stage judges nothing and starts no program.
///
/// Scenario: the machine answers git's question for the repository's top as no repository does, and the change is therefore unknown.
///
/// Expected behavior:
/// - the stage runs, as every stage does when the change is unknown;
/// - it starts no generator, and finds nothing.
#[test]
fn outside_a_git_repository_the_stage_judges_nothing() {
    let fake = Fake::clean().answering(
        "git rev-parse --show-toplevel",
        Answer::Exits(128, String::new(), NOT_A_REPOSITORY.to_owned()),
    );

    let (decided, found) = judged(&fake).expect("the fake answers cargo and git");

    assert_eq!(decided, Decision::Run);
    assert!(!fake.ran("--against"));
    assert_eq!(found, Outcome::default());
}

/// The case of the refusal's `args` removed from the source and from the committed schema alike.
const AGAINST: &str = include_str!("../cases/gen/against.txt");

/// What a case of the stage recorded.
struct Recorded {
    /// The machine in git with the change, measured from the recorded commit, answering each command of the stage as it was answered.
    fake: Fake,
    /// Each command of the stage, as the real run started it, with what it printed.
    answers: Vec<(String, String)>,
    /// What the real `verify` printed on standard output.
    printed: Vec<String>,
    /// How the real `verify` ended.
    exit: u8,
}

/// Reads a case of the stage: `=== from` gives the commit measured from, a
/// `=== <command>: exit <code>` section a command's answer, and the section
/// of `verify` what it printed. A case that holds no `verify` is read with an
/// exit that no program gives, so that its replay fails.
fn recorded(case: &str, changed: &str) -> Recorded {
    let mut fake = Fake::clean().in_git(changed, "");
    let (mut answers, mut printed, mut exit) = (Vec::new(), Vec::new(), u8::MAX);
    for section in case.split("\n=== ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        let body = body.trim_end_matches('\n');
        let (command, code) = title.rsplit_once(": exit ").unwrap_or((title, ""));
        if title == "from" {
            fake = fake.answering("git merge-base", exits(0, &format!("{body}\n")));
        } else if command.starts_with("verify") {
            printed = body.lines().map(str::to_owned).collect();
            exit = code.parse().unwrap_or(u8::MAX);
        } else {
            let printed = body.replace("\\0", "\0");
            fake = fake.answering(command, exits(code.parse().unwrap_or(i32::MIN), &printed));
            answers.push((command.to_owned(), printed));
        }
    }
    Recorded {
        fake,
        answers,
        printed,
        exit,
    }
}

/// A break written into the source and into the committed schema alike is `OUT-003`, judged against the base's file.
///
/// Scenario: a real `verify` judged a change that drops the refusal's `args` from the source of the schemas and, by hand, from the committed schema of an output, which `gen --check` and the crate's tests then pass; the stage runs on a machine that answers git and the generator as they answered it.
///
/// Expected behavior:
/// - the stage gives the `OUT-003` line that the real `verify` printed, and no other;
/// - it ends with findings, as the real run did;
/// - it wrote the base's text, as git printed it, to its copy under the target directory;
/// - it ran the generator with `--against` that copy and the changed file.
#[test]
fn a_break_written_into_the_source_and_the_committed_schema_is_out_003_against_the_base() {
    let case = recorded(
        AGAINST,
        "M\0crates/formats/schemas/output.v1.json\0M\0crates/formats/src/output/schema.rs\0",
    );

    let (_, found) = judged(&case.fake).expect("the fake answers cargo and git");

    let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
    let refused: Vec<String> = case
        .printed
        .iter()
        .filter(|line| line.starts_with("[OUT-003] "))
        .cloned()
        .collect();
    assert_eq!((lines.len(), lines), (1, refused));
    assert_eq!(found.exit(), Exit::Findings);
    assert_eq!(found.exit().code(), case.exit);
    let shown = case
        .answers
        .iter()
        .find(|(command, _)| command.starts_with("git show "))
        .map(|(_, text)| text.clone());
    assert_eq!(
        case.fake
            .written("/r/target/xtask/schemas/base/crates/formats/schemas/output.v1.json"),
        shown
    );
    assert!(case.fake.ran(
        "--example schemas -- --against /r/target/xtask/schemas/base/crates/formats/schemas/output.v1.json crates/formats/schemas/output.v1.json"
    ));
}
