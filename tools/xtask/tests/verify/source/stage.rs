// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `source` on the fake machine: which files it hands to the
//! reader, in one run, and what it makes of the answer.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, heads, run, tool_lines};

/// Where the copy of a file is kept on the fake machine.
fn copy(path: &str) -> String {
    format!("/r/target/xtask/source/{path}")
}

/// ast-grep's answer that it read a copy: the match of its language's rule
/// `file`.
fn read_at(path: &str, language: &str) -> String {
    format!(
        r#"{{"file":"{}","range":{{"byteOffset":{{"end":9,"start":0}},"start":{{"line":0}}}},"ruleId":"{language}-file"}}"#,
        copy(path)
    )
}

/// ast-grep's match of a test named `name` in a copy, at its line 3.
fn test_at(path: &str, rule: &str, name: &str) -> String {
    format!(
        r#"{{"file":"{}","metaVariables":{{"single":{{"NAME":{{"text":"{name}"}}}}}},"range":{{"byteOffset":{{"end":30,"start":10}},"start":{{"line":2}}}},"ruleId":"{rule}"}}"#,
        copy(path)
    )
}

const LIB: &str = "tools/xtask/src/lib.rs";
const PY: &str = "python/tests/test_a.py";

/// A machine in a git repository whose change is `tracked`, which holds one
/// Rust file of the tool's crate, one test file of the Python member and a
/// file of the member that holds no tests by its name.
fn machine(tracked: &str) -> Fake {
    Fake::clean()
        .in_git(tracked, "")
        .with_file(&format!("/r/{LIB}"), "fn a() {}\n")
        .with_file(&format!("/r/{PY}"), "def test_a():\n    pass\n")
        .with_file("/r/python/src/importa/version.py", "VERSION = 1\n")
}

/// The stage reads the Rust files of a crate that the change affects, and
/// a test with no oracle and no doc is two findings at its line.
///
/// Scenario: the change edits a Rust file of the tool's crate and nothing
/// of the Python member; ast-grep answers that the file holds one test,
/// with no oracle and no doc.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the copy of the Rust
///   file alone: the member's files are not read;
/// - the test is one finding of `TEST-005` and one of `TEST-017`, at its
///   line 3.
#[test]
fn the_stage_reads_the_rust_files_of_an_affected_crate_and_judges_each_test() {
    let answer = [read_at(LIB, "rust"), test_at(LIB, "rust-test", "t")].join("\n");
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .answering("/r/target/xtask/source/sgconfig.yml", exits(0, &answer));

    let run = run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!("--json=stream -- {}", copy(LIB))));
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-005] tools/xtask/src/lib.rs:3",
            "[TEST-017] tools/xtask/src/lib.rs:3"
        ]
    );
}

/// The stage reads the member's test files when the change touches the
/// member, and no other file of it.
///
/// Scenario: the change edits a file of the Python member and no Rust
/// file; ast-grep answers that the member's test file holds one test, with
/// no oracle and no docstring.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the copy of the test
///   file alone: the member's other file and the Rust file are not read;
/// - the test is one finding of each lint, at its line 3, and the fix of
///   its doc gives the skeleton of a docstring.
#[test]
fn the_stage_reads_the_member_s_test_files_when_the_change_touches_the_member() {
    let answer = [read_at(PY, "python"), test_at(PY, "python-def", "test_a")].join("\n");
    let fake = machine("M\0python/src/importa/version.py\0")
        .answering("/r/target/xtask/source/sgconfig.yml", exits(0, &answer));

    let run = run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!("--json=stream -- {}", copy(PY))));
    let ours: Vec<String> = heads(&run.out)
        .into_iter()
        .filter(|head| head.starts_with("[TEST-0"))
        .collect();
    assert_eq!(
        ours,
        [
            "[TEST-005] python/tests/test_a.py:3",
            "[TEST-017] python/tests/test_a.py:3"
        ]
    );
    assert!(run.out.iter().any(
        |line| line.starts_with("[TEST-005]") && line.contains("As the function's docstring:")
    ));
}

/// A file that ast-grep gives no answer for is the stage's failed tool, and
/// never a clean file.
///
/// Scenario: the change edits the Rust file, and ast-grep prints nothing
/// for the stage's copies.
///
/// Expected behavior:
/// - the run exits with a failed tool and no finding;
/// - one line names ast-grep, the file and its size.
#[test]
fn a_file_with_no_answer_is_the_stage_s_failed_tool() {
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .answering("/r/target/xtask/source/sgconfig.yml", exits(0, ""));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `ast-grep` failed: `ast-grep scan` gave no answer for `tools/xtask/src/lib.rs`, a file of 10 bytes, so its tests cannot be read. — fix: Split the file if it is too large for ast-grep, which passes over one of more than some 200,000 lines; else run `ast-grep scan` over it alone to read what stops it."
        ]
    );
}

/// The stage does not run for a change that touches no crate and nothing of
/// the member, and says so.
///
/// Scenario: the change edits the root's `README.md` alone.
///
/// Expected behavior:
/// - ast-grep is not started for the stage;
/// - the stage's note says what the change does not touch.
#[test]
fn the_stage_does_not_run_for_a_change_that_touches_no_crate_and_nothing_of_the_member() {
    let fake = machine("M\0README.md\0");

    let run = run("verify --fast", &fake);

    assert!(!fake.ran("/r/target/xtask/source/sgconfig.yml"));
    assert!(run.err.contains(
        &"note: `source` did not run. The change touches no Rust crate, no file of the workspace's build and nothing under `python/`.".to_owned()
    ));
}
