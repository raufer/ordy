// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of both sides of a change, on the fake machine alone: which
//! files are read and what git and ast-grep are asked for them, that every
//! file given owes an answer, and that no failure on the way reads as "no
//! test".

use xtask::finding::Exit;

use super::NONE;
use crate::fake::{Answer, Fake, exits, heads, run, tool_lines};

/// Where the copy of a file's text at the base is kept on the fake machine.
pub(super) fn base(path: &str) -> String {
    format!("/r/target/xtask/known/base/{path}")
}

/// Where the copy of a file's text in the change is kept.
pub(super) fn head(path: &str) -> String {
    format!("/r/target/xtask/known/head/{path}")
}

/// ast-grep's answer that it read a copy: the match of `rust-file`.
pub(super) fn read_at(copy: &str) -> String {
    format!(
        r#"{{"file":"{copy}","range":{{"byteOffset":{{"end":900,"start":0}},"start":{{"line":0}}}},"ruleId":"rust-file"}}"#
    )
}

/// ast-grep's match of a test named `name` in a copy, at the place `slot`.
pub(super) fn test_at(copy: &str, name: &str, slot: u64) -> String {
    let (start, end, line) = (slot * 100 + 10, slot * 100 + 90, slot * 10);
    format!(
        r#"{{"file":"{copy}","metaVariables":{{"single":{{"NAME":{{"text":"{name}"}}}}}},"range":{{"byteOffset":{{"end":{end},"start":{start}}},"start":{{"line":{line}}}}},"ruleId":"rust-test"}}"#
    )
}

/// ast-grep's match of `mod <name>;` in a copy.
pub(super) fn declared_at(copy: &str, name: &str) -> String {
    format!(
        r#"{{"file":"{copy}","metaVariables":{{"single":{{"NAME":{{"text":"{name}"}}}}}},"range":{{"byteOffset":{{"end":30,"start":20}},"start":{{"line":4}}}},"ruleId":"rust-declared"}}"#
    )
}

/// The fake machine in a git repository whose change is `tracked`, whose
/// base holds `held`, each with some text there and in the change, and
/// whose ast-grep prints `scan`.
pub(super) fn machine(tracked: &str, held: &[&str], scan: &[String]) -> Fake {
    let listed = held.join("\0");
    let mut fake = Fake::clean()
        .in_git(tracked, "")
        .answering("git ls-tree", exits(0, &listed))
        .answering("git show", exits(0, "fn main() {}\n"))
        .answering("ast-grep scan", exits(0, &scan.join("\n")));
    for path in held {
        fake = fake.with_file(&format!("/r/{path}"), "fn main() {}\n");
    }
    fake
}

const FINDING: &str = "tools/xtask/src/finding.rs";

/// Only the Rust files that the change touches are read, each as a copy of
/// both sides when the base holds it, and a deleted file is every test in it
/// removed.
///
/// Scenario: the change edits one Rust file, adds one, deletes one whose
/// base holds a test, and edits a file that is not Rust.
///
/// Expected behavior:
/// - git is asked for the three Rust files alone, and shows the two that the
///   base holds;
/// - ast-grep is run once, with the tool's own configuration, and after
///   `--` the copies alone: the change's copy of the file that still
///   exists, then the base's copy of both;
/// - the test of the deleted file is one `TEST-016` finding.
#[test]
fn only_the_rust_files_the_change_touches_are_read_and_a_deleted_file_loses_its_tests() {
    let gone = "tools/xtask/src/gone.rs";
    let scan = [
        read_at(&head(FINDING)),
        read_at(&base(FINDING)),
        read_at(&base(gone)),
        test_at(&base(gone), "works", 1),
    ];
    let fake = machine(
        "M\0README.md\0A\0tools/xtask/src/added.rs\0M\0tools/xtask/src/finding.rs\0D\0tools/xtask/src/gone.rs\0",
        &[FINDING, gone],
        &scan,
    );

    let run = run("verify --fast", &fake);

    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/gone.rs:1"]);
    assert_eq!(
        fake.lines("git ls-tree"),
        [
            "git ls-tree -z --name-only 0123456789ab -- tools/xtask/src/added.rs tools/xtask/src/finding.rs tools/xtask/src/gone.rs"
        ]
    );
    assert_eq!(
        fake.lines("git show"),
        [
            "git show 0123456789ab:./tools/xtask/src/finding.rs",
            "git show 0123456789ab:./tools/xtask/src/gone.rs",
        ]
    );
    let scans = fake.lines("ast-grep scan");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].starts_with(
        "ast-grep scan --config /r/target/xtask/known/sgconfig.yml --inline-rules id: rust-file"
    ));
    assert!(scans[0].ends_with(&format!(
        "--json=stream -- {} {} {}",
        head(FINDING),
        base(FINDING),
        base(gone)
    )));
}

/// A test moved to another file is a removal where it was.
///
/// Scenario: the change edits two Rust files that the base holds; the base's
/// copy of the first holds a test named `works`, and in the change the second
/// holds a test of that name and the first holds none.
///
/// Expected behavior:
/// - one `TEST-016` finding, at the first file.
#[test]
fn a_test_moved_to_another_file_is_a_removal_where_it_was() {
    let (a, b) = ("tools/xtask/src/a.rs", "tools/xtask/src/b.rs");
    let scan = [
        read_at(&head(a)),
        read_at(&head(b)),
        read_at(&base(a)),
        read_at(&base(b)),
        test_at(&base(a), "works", 1),
        test_at(&head(b), "works", 1),
    ];
    let fake = machine(
        "M\0tools/xtask/src/a.rs\0M\0tools/xtask/src/b.rs\0",
        &[a, b],
        &scan,
    );

    let run = run("verify --fast", &fake);

    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/a.rs:1"]);
}

/// A change that adds files alone reads no test, and writes nothing.
///
/// Scenario: the change adds one Rust file, which the base does not hold,
/// on a machine where the folder of the copies cannot be written.
///
/// Expected behavior:
/// - the run is clean: with nothing to read, nothing is written;
/// - no file is shown at the base, and ast-grep does not run.
#[test]
fn a_change_that_adds_files_alone_reads_no_test() {
    let fake =
        machine("A\0tools/xtask/src/added.rs\0", &[], &[]).unwritable("/r/target/xtask/known");

    let run = run("verify --fast", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::<String>::new()));
    assert!(!fake.ran("git show") && !fake.ran("ast-grep scan"));
}

/// A file that ast-grep gives no answer for is its failure, and never "no
/// tests".
///
/// Scenario: the change edits one Rust file that the base holds; ast-grep
/// answers for the base's copy, which holds a test, and prints nothing for
/// the change's copy, as it does for a file too large for it.
///
/// Expected behavior:
/// - the run exits 2, and no test is reported as removed;
/// - one line names `ast-grep`, the file, the side and its size.
#[test]
fn a_file_that_ast_grep_gives_no_answer_for_is_its_failure_and_never_no_tests() {
    let scan = [read_at(&base(FINDING)), test_at(&base(FINDING), "works", 1)];
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &scan);

    let run = run("verify --fast", &fake);

    assert_eq!(
        (run.exit, run.out),
        (Exit::ToolFailed, Vec::<String>::new())
    );
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `ast-grep` failed: `ast-grep scan` gave no answer for `tools/xtask/src/finding.rs` as the change holds it, a file of 13 bytes, so its tests cannot be read. — fix: Split the file if it is too large for ast-grep, which passes over one of more than some 200,000 lines; else run `ast-grep scan` over it alone to read what stops it."
        ]
    );
}

/// Matches in a file without the answer that it was read are no answer.
///
/// Scenario: ast-grep answers for the base's copy; for the change's copy it
/// prints the match of a test, and not the match that says the file was
/// read whole.
///
/// Expected behavior:
/// - the run exits 2 and names the file: a part of an answer is none.
#[test]
fn matches_in_a_file_without_the_answer_that_it_was_read_are_no_answer() {
    let scan = [
        read_at(&base(FINDING)),
        test_at(&base(FINDING), "works", 1),
        test_at(&head(FINDING), "works", 1),
    ];
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &scan);

    let run = run("verify --fast", &fake);

    assert_eq!(
        (run.exit, run.out),
        (Exit::ToolFailed, Vec::<String>::new())
    );
    assert!(tool_lines(&run.err).iter().any(|line| {
        line.contains("gave no answer for `tools/xtask/src/finding.rs` as the change holds it")
    }));
}

/// A file with no text owes no answer.
///
/// Scenario: the change empties a Rust file whose base holds a test;
/// ast-grep answers for the base's copy and prints nothing for the empty one.
///
/// Expected behavior:
/// - no tool fails;
/// - the test is one `TEST-016` finding, as removed.
#[test]
fn a_file_with_no_text_owes_no_answer() {
    let scan = [read_at(&base(FINDING)), test_at(&base(FINDING), "works", 1)];
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &scan)
        .with_file("/r/tools/xtask/src/finding.rs", "");

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// ast-grep's answer for a file is read under the path it was given, and
/// under no other.
///
/// Scenario: ast-grep answers for the base's copy under its own path, and
/// for the change's copy under a path made relative, which is not the path
/// it was given.
///
/// Expected behavior:
/// - the answer under another path is no answer: the run exits 2 and names
///   the file.
#[test]
fn an_answer_under_a_path_that_was_not_given_is_no_answer() {
    let scan = [
        read_at(&base(FINDING)),
        read_at("target/xtask/known/head/tools/xtask/src/finding.rs"),
    ];
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &scan);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert!(tool_lines(&run.err).iter().any(|line| {
        line.contains("gave no answer for `tools/xtask/src/finding.rs` as the change holds it")
    }));
}

/// A missing ast-grep is its failure, and no test is taken for kept.
///
/// Scenario: the change touches a Rust file that the base holds, and
/// `ast-grep` is not on `PATH`.
///
/// Expected behavior:
/// - the run exits 2;
/// - one line names `ast-grep` and how to install it at its pin.
#[test]
fn a_missing_ast_grep_is_its_failure_and_no_test_is_taken_for_kept() {
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &[])
        .answering("ast-grep scan", Answer::Missing);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert!(tool_lines(&run.err).contains(&"tool `ast-grep` failed: The program `ast-grep` was not found on `PATH`. — fix: Install it with `cargo install --locked ast-grep --version 0.51.3`."));
}

/// An ast-grep that fails is its failure, and no test is taken for kept.
///
/// Scenario: the change touches a Rust file that the base holds, and
/// ast-grep's scan exits 2 with an error on standard error.
///
/// Expected behavior:
/// - the run exits 2;
/// - one line names `ast-grep`, its exit and what it printed.
#[test]
fn an_ast_grep_that_fails_is_its_failure_and_no_test_is_taken_for_kept() {
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &[]).answering(
        "ast-grep scan",
        Answer::Exits(2, String::new(), "Error: Cannot parse rule\n".to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(tool_lines(&run.err).len(), 1);
    assert!(tool_lines(&run.err)[0].starts_with(
        "tool `ast-grep` failed: `ast-grep scan` ended with code 2 and reported no finding. It printed: Error: Cannot parse rule"
    ));
}

/// What git 2.50.1 printed on standard error for a commit that it does not
/// hold.
const NO_SUCH_COMMIT: &str = "fatal: Not a valid object name 0123456789ab\n";

/// A git that cannot list or show the base's files is its failure, and
/// never "no test".
///
/// Scenario: the change touches a Rust file; first `git ls-tree` exits 128
/// with git's own message of a commit that it does not hold, then
/// `git ls-tree` answers and `git show` exits 128.
///
/// Expected behavior:
/// - each run exits 2, and names `git`, the command that failed and git's
///   reason;
/// - the fix names a shallow history, since git's reason is of a commit it
///   does not hold;
/// - ast-grep does not run.
#[test]
fn a_git_that_cannot_list_or_show_the_base_s_files_is_its_failure_and_never_no_test() {
    let failing = |command: &str| {
        machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &[]).answering(
            command,
            Answer::Exits(128, String::new(), NO_SUCH_COMMIT.to_owned()),
        )
    };

    for command in ["git ls-tree", "git show"] {
        let fake = failing(command);

        let run = run("verify --fast", &fake);

        let name = command.trim_start_matches("git ");
        assert_eq!(run.exit, Exit::ToolFailed, "{command}");
        assert_eq!(
            tool_lines(&run.err),
            [format!(
                "tool `git` failed: `git {name}` failed while the branch was read. It printed: fatal: Not a valid object name 0123456789ab. — fix: Run `git {name}` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`."
            )]
        );
        assert!(!fake.ran("ast-grep scan"));
    }
}

/// A git that cannot start says so, and its fix names no shallow history.
///
/// Scenario: the change touches a Rust file, and the system refuses to
/// start `git ls-tree`, as it does for a command line that is too long.
///
/// Expected behavior:
/// - the run exits 2, and the one line gives the system's reason;
/// - the fix says to run the command, and nothing of a shallow history.
#[test]
fn a_git_that_cannot_start_says_so_and_its_fix_names_no_shallow_history() {
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &[])
        .answering("git ls-tree", Answer::Missing);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `git` failed: `git ls-tree` failed while the branch was read. The program `git` was not found on `PATH`. — fix: Run `git ls-tree` in the repository to read its error, and correct what stops it."
        ]
    );
}

/// A copy that cannot be written is the tool's failure, and no test is
/// taken for kept.
///
/// Scenario: the change touches a Rust file that the base holds, and nothing
/// can be written under the folder of the base's copies.
///
/// Expected behavior:
/// - the run exits 2, and names the copy and the system's reason;
/// - ast-grep does not run.
#[test]
fn a_copy_that_cannot_be_written_is_the_tool_s_failure() {
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &[])
        .unwritable("/r/target/xtask/known/base");

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: `/r/target/xtask/known/base/tools/xtask/src/finding.rs` cannot be written: Permission denied. — fix: Make `/r/target/xtask/known` writable, and run `cargo xtask verify` again."
        ]
    );
    assert!(!fake.ran("ast-grep scan"));
}

/// A changed file that cannot be read is the tool's failure.
///
/// Scenario: the base holds a Rust file that the change touches, and the
/// file cannot be read as the change holds it.
///
/// Expected behavior:
/// - the run exits 2, and names the file and the system's reason.
#[test]
fn a_changed_file_that_cannot_be_read_is_the_tool_s_failure() {
    let fake = Fake::clean()
        .in_git("M\0tools/xtask/src/finding.rs\0", "")
        .answering("git ls-tree", exits(0, "tools/xtask/src/finding.rs\0"));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: The changed file `tools/xtask/src/finding.rs` cannot be read: No such file or directory. — fix: Make the file readable as text, and run `cargo xtask verify` again."
        ]
    );
}

/// A change of nine thousand Rust files is asked of git in batches.
///
/// Scenario: the change adds 9,000 Rust files, whose paths together hold
/// more than a command line of the tool does; the base holds none of them.
///
/// Expected behavior:
/// - the run is clean;
/// - git is asked in more than one command, each within the tool's own
///   bound, and together they name every file once.
#[test]
fn a_change_of_nine_thousand_rust_files_is_asked_of_git_in_batches() {
    let files: Vec<String> = (0..9000)
        .map(|at| format!("tools/xtask/src/generated/file_{at:04}.rs"))
        .collect();
    let tracked = format!("A\0{}\0", files.join("\0A\0"));
    let fake = machine(&tracked, &[], &[]);

    let run = run("verify --fast", &fake);

    let asked = fake.lines("git ls-tree");
    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::<String>::new()));
    assert!(asked.len() > 1 && asked.iter().all(|line| line.len() < 100_100));
    assert_eq!(
        asked
            .iter()
            .map(|line| line.matches("file_").count())
            .sum::<usize>(),
        9000
    );
}

/// A change of many Rust files that the base holds is given to ast-grep in
/// batches.
///
/// Scenario: the change edits 600 Rust files that the base holds, whose
/// copies' paths together hold more than a command line of the tool does;
/// ast-grep answers for every copy.
///
/// Expected behavior:
/// - the run is clean;
/// - ast-grep is run more than once, and together its runs are given each
///   of the 1,200 copies once.
#[test]
fn a_change_of_many_rust_files_that_the_base_holds_is_given_to_ast_grep_in_batches() {
    let files: Vec<String> = (0..600)
        .map(|at| format!("tools/xtask/src/generated/a_file_with_a_long_name_{at:04}.rs"))
        .collect();
    let held: Vec<&str> = files.iter().map(String::as_str).collect();
    let scan: Vec<String> = files
        .iter()
        .flat_map(|file| [read_at(&head(file)), read_at(&base(file))])
        .collect();
    let fake = machine(&format!("M\0{}\0", files.join("\0M\0")), &held, &scan);

    let run = run("verify --fast", &fake);

    let scans = fake.lines("ast-grep scan");
    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::<String>::new()));
    assert!(scans.len() > 1);
    assert_eq!(
        scans
            .iter()
            .map(|line| line.matches("/a_file_with_a_long_name_").count())
            .sum::<usize>(),
        1200
    );
}
