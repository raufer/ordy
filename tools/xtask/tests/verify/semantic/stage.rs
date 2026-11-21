// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `rule-files` of `verify`: what is judged of the rule files
//! and of their cases with no far side, where nobody runs the command.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, heads, run};
use crate::semantic::far::{Far, PATH, RULE, ran};

/// The file that the stand-in case points into: two tests.
const SAMPLE: &str = "// The sample.\n\n#[test]\nfn honest() {}\n\n#[test]\nfn hollow() {}\n";

/// One case of the stand-in rule, on line 1, which names a test that the
/// sample does not open.
const STALE: &str = "[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"crates/a/src/lib.rs::absent\"\nexpect = \"fire\"\nwhy = \"its list names an outcome that nothing asserts\"\n";

/// The machine in git whose change is `change`, as git names it, which
/// tracks the sample alone, with the stand-in rule over a folder that is
/// not there and the stale case.
fn faulty(change: &str) -> Fake {
    Fake::clean()
        .in_git(change, "")
        .answering("git ls-files -z --cached", exits(0, &format!("{PATH}\0")))
        .with_file(
            "/r/.perch/rules/tests.yaml",
            &RULE.replace("crates/**/*.rs", "crates/nowhere/**/*.rs"),
        )
        .with_file("/r/.perch/rules/cases.toml", STALE)
        .with_file(&format!("/r/{PATH}"), SAMPLE)
}

/// The note of the stage in what a run printed on standard error.
fn noted(err: &[String]) -> Option<&str> {
    let notes = err.iter().filter_map(|line| line.strip_prefix("note: "));
    notes
        .into_iter()
        .find(|note| note.starts_with("`rule-files` "))
}

/// The stage gives what the command gives with no far side, and starts
/// nothing of perch.
///
/// Scenario: a change edits a rule file. The tree's one rule covers no
/// tracked file, and its one labelled case names a test that its file
/// does not open. `verify --fast` runs, and then the command, on the same
/// tree, with no endpoint named.
///
/// Expected behavior:
/// - `verify` prints two findings of `semantic`: at the case's line, and
///   at the line of the rule's `where`;
/// - its exit is 1, and the note of the stage `rule-files` counts the two;
/// - the command prints the same two lines;
/// - `verify` starts neither npm, nor Node, nor perch.
#[test]
fn the_stage_gives_what_the_command_gives_with_no_far_side() {
    let fake = faulty("M\0.perch/rules/tests.yaml\0");

    let verified = run("verify --fast", &fake);

    assert_eq!(
        heads(&verified.out),
        [
            "[semantic] .perch/rules/cases.toml:1",
            "[semantic] .perch/rules/tests.yaml:2",
        ]
    );
    assert_eq!(verified.exit, Exit::Findings);
    let note = noted(&verified.err).unwrap_or_default();
    assert!(
        note.ends_with("with 2 finding(s) and 0 failed tool(s)."),
        "{note}"
    );
    for program in ["npm ", "node ", "perch"] {
        assert_eq!(fake.lines(program), Vec::<String>::new(), "{program}");
    }
    let asked = ran("semantic", &Far::on(faulty("M\0.perch/rules/tests.yaml\0")));
    assert_eq!(asked.out, verified.out);
}

/// The stage runs when a change touches the rule files, and under `--all`.
///
/// Scenario: the tree holds the same two faults, and a change edits the
/// sample alone, nothing under `.perch/`. The members are `verify --fast`
/// and `verify --fast --all`.
///
/// Expected behavior:
/// - the first does not run the stage: its note says that the change
///   touches nothing under `.perch/`, and neither fault is printed;
/// - the second runs it, and prints the two findings.
#[test]
fn the_stage_runs_when_a_change_touches_the_rule_files_and_under_all() {
    let change = format!("M\0{PATH}\0");

    let by_change = run("verify --fast", &faulty(&change));
    let whole = run("verify --fast --all", &faulty(&change));

    assert_eq!(
        noted(&by_change.err),
        Some("`rule-files` did not run. The change touches nothing under `.perch/`.")
    );
    assert_eq!(heads(&by_change.out), Vec::<String>::new());
    assert_eq!(
        heads(&whole.out),
        [
            "[semantic] .perch/rules/cases.toml:1",
            "[semantic] .perch/rules/tests.yaml:2",
        ]
    );
}
