// SPDX-License-Identifier: MIT OR Apache-2.0
//! The copies that ast-grep reads, on the fake machine: what is written in
//! them, that what a skip and a path say is read from the file itself, that
//! each batch's answers are kept, and that a file that cannot be read is a
//! failure beside what the rest of the change gives.

use xtask::finding::Exit;
use xtask::known::branch::{LINE, batches};

use super::NONE;
use super::reader::{LISTS, SCANS, base, declared_at, head, machine};
use crate::fake::{Fake, exits, heads, run, tool_lines};
use crate::syntax::{read_at, test_at};

const FINDING: &str = "tools/xtask/src/finding.rs";

/// ast-grep's match of a skip from byte `start` to byte `end` of a copy, on
/// the item at the place `slot`, as [`test_at`] counts places.
fn skip_at(copy: &str, start: u64, end: u64, slot: u64) -> String {
    skip_on(copy, start, end, (slot * 100 + 10, slot * 100 + 90))
}

/// ast-grep's match of a skip from byte `start` to byte `end` of a copy, on
/// the item that lies at `item`: `(20, 30)` is the `mod` of [`declared_at`].
pub(super) fn skip_on(copy: &str, start: u64, end: u64, item: (u64, u64)) -> String {
    let (from, to) = item;
    format!(
        r#"{{"file":"{copy}","metaVariables":{{"single":{{"ITEM":{{"range":{{"byteOffset":{{"end":{to},"start":{from}}}}}}}}}}},"range":{{"byteOffset":{{"end":{end},"start":{start}}},"start":{{"line":0}}}},"ruleId":"rust-skip"}}"#
    )
}

/// ast-grep's match of a `#[path]` whose value lies from byte `start` to
/// byte `end` of a copy, on the `mod` that [`declared_at`] gives.
pub(super) fn path_at(copy: &str, start: u64, end: u64) -> String {
    format!(
        r#"{{"file":"{copy}","metaVariables":{{"single":{{"ITEM":{{"range":{{"byteOffset":{{"end":30,"start":20}}}}}},"VALUE":{{"range":{{"byteOffset":{{"end":{end},"start":{start}}}}}}}}}}},"range":{{"byteOffset":{{"end":30,"start":0}},"start":{{"line":0}}}},"ruleId":"rust-path"}}"#
    )
}

/// The copy that ast-grep reads holds its own word spelt otherwise, and a
/// skip is read as the file itself spells it.
///
/// Scenario: a test stands under `#[cfg(feature = "ast-grep-ign0re")]` at
/// the base, and under `#[cfg(feature = "ast-grep-ignore")]` in the change;
/// ast-grep finds the skip at the same place in both copies.
///
/// Expected behavior:
/// - both copies are written with `ast-grep-ign0re`: the change's copy does
///   not hold the word that makes ast-grep pass over a line;
/// - the skip of the change is read as `ast-grep-ignore`, which the base
///   does not hold, so the test is one `TEST-016` finding that names it.
#[test]
fn the_copy_is_respelt_and_a_skip_is_read_as_the_file_spells_it() {
    let was = "#[cfg(feature = \"ast-grep-ign0re\")]\n#[test]\nfn works() {}\n";
    let now = "#[cfg(feature = \"ast-grep-ignore\")]\n#[test]\nfn works() {}\n";
    let scan = [
        read_at(&head(FINDING), "rust"),
        read_at(&base(FINDING), "rust"),
        test_at(&head(FINDING), "rust-test", "works", 1),
        test_at(&base(FINDING), "rust-test", "works", 1),
        skip_at(&head(FINDING), 0, 35, 1),
        skip_at(&base(FINDING), 0, 35, 1),
    ];
    let fake = machine("M\0tools/xtask/src/finding.rs\0", &[FINDING], &scan)
        .answering("git show", exits(0, was))
        .with_file("/r/tools/xtask/src/finding.rs", now);

    let run = run("verify --fast", &fake);

    assert_eq!(fake.written(&head(FINDING)).as_deref(), Some(was));
    assert_eq!(fake.written(&base(FINDING)).as_deref(), Some(was));
    assert_eq!(
        run.out,
        [
            "[TEST-016] tools/xtask/src/finding.rs:11: The change puts the test `works` under `#[cfg(feature = \"ast-grep-ignore\")]`, so it may not run, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test and change the code, or add the trailer `Test-Change: tools/xtask/src/finding.rs::works <reason>` to a commit of the branch."
        ]
    );
}

/// The file that a `#[path]` names is read as the file itself spells it.
///
/// Scenario: the base's `lib.rs` declares `mod quiet;` under
/// `#[path = "ast-grep-ignore.rs"]`, and the change's does not; that file,
/// which the change does not touch, holds one test.
///
/// Expected behavior:
/// - the file is looked for at the base under its own name, not under the
///   name that the copy spells;
/// - its test is one `TEST-016` finding.
#[test]
fn the_file_that_a_path_names_is_read_as_the_file_spells_it() {
    let (lib, quiet) = (
        "tools/xtask/src/lib.rs",
        "tools/xtask/src/ast-grep-ignore.rs",
    );
    let scan = [
        read_at(&head(lib), "rust"),
        read_at(&base(lib), "rust"),
        declared_at(&base(lib), "quiet"),
        path_at(&base(lib), 9, 29),
        read_at(&base(quiet), "rust"),
        test_at(&base(quiet), "rust-test", "hidden", 1),
    ];
    let fake = machine("M\0tools/xtask/src/lib.rs\0", &[lib], &scan)
        .answering(
            "git show",
            exits(0, "#[path = \"ast-grep-ignore.rs\"]\nmod quiet;\n"),
        )
        .answering(
            "-- tools/xtask/src/ast-grep-ignore.rs",
            exits(0, "tools/xtask/src/ast-grep-ignore.rs\0"),
        );

    let run = run("verify --fast", &fake);

    assert_eq!(
        fake.lines(LISTS).get(1).map(String::as_str),
        Some("git ls-tree -z --name-only 0123456789ab -- tools/xtask/src/ast-grep-ignore.rs")
    );
    assert_eq!(
        heads(&run.out),
        ["[TEST-016] tools/xtask/src/ast-grep-ignore.rs:11"]
    );
}

/// A change of many Rust files that the base holds is given to ast-grep in
/// batches, and the answers of each batch are kept.
///
/// Scenario: the change edits 600 Rust files that the base holds, fifteen
/// to a folder, whose copies' paths together hold more than a command line
/// of the tool does; ast-grep answers each run for the copies of that run
/// alone.
///
/// Expected behavior:
/// - the run is clean, and no tool fails: no copy is left without its
///   answer;
/// - ast-grep is run more than once, and together its runs are given each
///   of the 1,200 copies once.
#[test]
fn a_change_of_many_rust_files_is_given_to_ast_grep_in_batches_whose_answers_are_kept() {
    let files: Vec<String> = (0..600)
        .map(|at| {
            let folder = at / 15;
            format!("tools/xtask/src/generated/part_{folder:02}/a_file_with_a_long_name_{at:04}.rs")
        })
        .collect();
    let held: Vec<&str> = files.iter().map(String::as_str).collect();
    let copies: Vec<String> = files
        .iter()
        .map(|file| head(file))
        .chain(files.iter().map(|file| base(file)))
        .collect();
    let given: Vec<&str> = copies.iter().map(String::as_str).collect();
    let mut fake = machine(&format!("M\0{}\0", files.join("\0M\0")), &held, &[]);
    for batch in batches(&given, LINE) {
        let answers: Vec<String> = batch.iter().map(|copy| read_at(copy, "rust")).collect();
        let first = batch.first().copied().unwrap_or_default();
        fake = fake.answering(
            &format!("--json=stream -- {first} "),
            exits(0, &answers.join("\n")),
        );
    }

    let run = run("verify --fast", &fake);

    let scans = fake.lines(SCANS);
    assert_eq!(tool_lines(&run.err), NONE);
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

/// A file that cannot be read is a failure beside the findings of the rest.
///
/// Scenario: the change edits two Rust files whose base holds a test each;
/// the first loses its test, and the second cannot be read as the change
/// holds it; then the same, where the second is read and ast-grep gives no
/// answer for its copy.
///
/// Expected behavior:
/// - the first file's test is one `TEST-016` finding, and the run exits 1;
/// - the second file is one line of a failed tool, which names it;
/// - no test of the second file is reported as removed.
#[test]
fn a_file_that_cannot_be_read_is_a_failure_beside_the_findings_of_the_rest() {
    let (a, b) = ("tools/xtask/src/a.rs", "tools/xtask/src/b.rs");
    let scan = [
        read_at(&head(a), "rust"),
        read_at(&base(a), "rust"),
        test_at(&base(a), "rust-test", "works", 1),
        read_at(&base(b), "rust"),
        test_at(&base(b), "rust-test", "kept", 1),
    ];
    let tracked = "M\0tools/xtask/src/a.rs\0M\0tools/xtask/src/b.rs\0";
    let unread = Fake::clean()
        .in_git(tracked, "")
        .answering("git ls-tree", exits(0, &format!("{a}\0{b}\0")))
        .answering("git show", exits(0, "fn main() {}\n"))
        .answering("ast-grep scan", exits(0, &scan.join("\n")))
        .with_file(&format!("/r/{a}"), "fn main() {}\n");
    let unanswered = machine(tracked, &[a, b], &scan);

    let first = run("verify --fast", &unread);
    let second = run("verify --fast", &unanswered);

    for run in [&first, &second] {
        assert_eq!(run.exit, Exit::Findings);
        assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/a.rs:1"]);
    }
    assert_eq!(
        tool_lines(&first.err),
        [
            "tool `xtask` failed: The changed file `tools/xtask/src/b.rs` cannot be read: No such file or directory. — fix: Make the file readable as text, and run `cargo xtask verify` again."
        ]
    );
    assert_eq!(tool_lines(&second.err).len(), 1);
    assert!(tool_lines(&second.err)[0].starts_with(
        "tool `ast-grep` failed: `ast-grep scan` gave no answer for `tools/xtask/src/b.rs` as the change holds it"
    ));
}
