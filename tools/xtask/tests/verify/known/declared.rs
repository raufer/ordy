// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `mod` line that the change takes away, on the fake machine: the file it
//! declared is found and read at the base, and so is each file that one
//! declares in turn, unless a file of the change still declares it: a
//! binary's root renamed by its `[[bin]] path` among them.

use super::NONE;
use super::reader::{base, declared_at, head, machine};
use crate::fake::{Fake, exits, metadata, run, tool_lines};
use crate::syntax::{read_at, test_at};

/// The fake machine in a git repository whose change is `tracked`, whose
/// base holds `held` of the changed files, where the change holds the files
/// of `stands`, and whose ast-grep prints `scan`. Each of `elsewhere` is a
/// file that the change does not touch, which git lists at the base when it
/// is asked for it with its `mod.rs` twin.
pub(super) fn repository(
    tracked: &str,
    held: &[&str],
    stands: &[&str],
    elsewhere: &[&str],
    scan: &[String],
) -> Fake {
    let mut fake = machine(tracked, &[], scan).answering("git ls-tree", exits(0, ""));
    let changed: Vec<&str> = tracked.split('\0').filter(|part| part.len() > 1).collect();
    fake = fake.answering(
        &format!("-- {}", changed.join(" ")),
        exits(0, &held.join("\0")),
    );
    for file in elsewhere {
        let twin = file.replace(".rs", "/mod.rs");
        fake = fake
            .answering(&format!("-- {file} {twin}"), exits(0, file))
            .with_file(&format!("/r/{file}"), "fn main() {}\n");
    }
    for file in stands {
        fake = fake.with_file(&format!("/r/{file}"), "fn main() {}\n");
    }
    fake
}

/// The line of a finding for a test of `file` at the place `slot`, whose
/// `mod` line the change took away as `taken` says.
pub(super) fn told(file: &str, slot: u32, test: &str, taken: &str) -> String {
    format!(
        "[TEST-016] {file}:{}: The change {taken}, so the test `{test}` of this file may not be compiled, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test and change the code, or add the trailer `Test-Change: {file}::{test} <reason>` to a commit of the branch.",
        slot * 10 + 1
    )
}

/// A `mod` line that the change removes takes the tests of its file with
/// it, though the change does not touch that file.
///
/// Scenario: the base's `lib.rs` declares `mod tests;` and the change's does
/// not; `tests.rs` beside it, which the change does not touch, holds two
/// tests at the base and declares `mod deep;`, whose file `tests/deep.rs`
/// holds one more.
///
/// Expected behavior:
/// - the file that the `mod` declared is looked for beside `lib.rs`, and
///   read at the base, and so is the file that it declares in turn;
/// - each of the three tests is one `TEST-016` finding at its own file,
///   which says that it may not be compiled, and whose fix names the test
///   there.
#[test]
fn a_mod_line_that_the_change_removes_takes_the_tests_of_its_file_with_it() {
    let (lib, tests) = ("tools/xtask/src/lib.rs", "tools/xtask/src/tests.rs");
    let first = [
        read_at(&head(lib), "rust"),
        read_at(&base(lib), "rust"),
        declared_at(&base(lib), "tests"),
    ];
    let deep = "tools/xtask/src/tests/deep.rs";
    let second = [
        read_at(&base(tests), "rust"),
        test_at(&base(tests), "rust-test", "one", 1),
        test_at(&base(tests), "rust-test", "two", 2),
        declared_at(&base(tests), "deep"),
    ];
    let third = [
        read_at(&base(deep), "rust"),
        test_at(&base(deep), "rust-test", "three", 3),
    ];
    let fake = machine("M\0tools/xtask/src/lib.rs\0", &[lib], &first)
        .answering(
            "-- tools/xtask/src/tests.rs tools/xtask/src/tests/mod.rs",
            exits(0, "tools/xtask/src/tests.rs\0"),
        )
        .answering(
            &format!("--json=stream -- {}", base(tests)),
            exits(0, &second.join("\n")),
        )
        .answering(
            "-- tools/xtask/src/tests/deep.rs tools/xtask/src/tests/deep/mod.rs",
            exits(0, "tools/xtask/src/tests/deep.rs\0"),
        )
        .answering(
            &format!("--json=stream -- {}", base(deep)),
            exits(0, &third.join("\n")),
        );

    let run = run("verify --fast", &fake);

    let taken = "removes `mod tests;` from `tools/xtask/src/lib.rs`";
    assert_eq!(
        run.out,
        [
            told(tests, 1, "one", taken),
            told(tests, 2, "two", taken),
            told(deep, 3, "three", taken),
        ]
    );
}

/// A test that the change removes from a file whose `mod` line it also
/// removes is reported once, as removed.
///
/// Scenario: the change removes `mod tests;` from `lib.rs`, and in
/// `tests.rs` it removes the test `one` and keeps the test `two`.
///
/// Expected behavior:
/// - `one` is one finding, as removed, and not a second one as not
///   compiled;
/// - `two` is one finding, as not compiled.
#[test]
fn a_test_removed_from_a_file_that_is_unhooked_too_is_reported_once() {
    let (lib, tests) = ("tools/xtask/src/lib.rs", "tools/xtask/src/tests.rs");
    let scan = [
        read_at(&head(lib), "rust"),
        read_at(&head(tests), "rust"),
        read_at(&base(lib), "rust"),
        read_at(&base(tests), "rust"),
        declared_at(&base(lib), "tests"),
        test_at(&base(tests), "rust-test", "one", 1),
        test_at(&base(tests), "rust-test", "two", 2),
        test_at(&head(tests), "rust-test", "two", 2),
    ];
    let fake = machine(
        "M\0tools/xtask/src/lib.rs\0M\0tools/xtask/src/tests.rs\0",
        &[lib, tests],
        &scan,
    );

    let run = run("verify --fast", &fake);

    let told: Vec<(&str, bool)> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(": "))
        .map(|(head, rest)| (head, rest.starts_with("The change removes the test")))
        .collect();
    assert_eq!(
        told,
        [
            ("[TEST-016] tools/xtask/src/tests.rs:1", true),
            ("[TEST-016] tools/xtask/src/tests.rs:21", false),
        ]
    );
}

pub(super) const GONE: &str = "tools/xtask/src/o/tests/mod.rs";
pub(super) const LINE: &str = "tools/xtask/src/o/tests/line.rs";

/// The `mod` lines of a deleted file are followed as removed lines.
///
/// Scenario: the change deletes `o/tests/mod.rs`, which declares
/// `mod line;`, and touches nothing else; `o/tests/line.rs` holds one test.
///
/// Expected behavior:
/// - the test of `line.rs` is one `TEST-016` finding, which names the
///   deleted file and the line that it held.
#[test]
fn the_mod_lines_of_a_deleted_file_are_followed_as_removed_lines() {
    let scan = [
        read_at(&base(GONE), "rust"),
        declared_at(&base(GONE), "line"),
        read_at(&base(LINE), "rust"),
        test_at(&base(LINE), "rust-test", "reads", 1),
    ];
    let fake = repository(&format!("D\0{GONE}\0"), &[GONE], &[], &[LINE], &scan);

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(
        run.out,
        [told(
            LINE,
            1,
            "reads",
            "deletes `tools/xtask/src/o/tests/mod.rs`, which declares `mod line;`"
        )]
    );
}

const MAIN: &str = "tools/xtask/src/main.rs";
const PROGRAM: &str = "tools/xtask/src/program.rs";
const PLANTED: &str = "tools/xtask/src/planted.rs";

/// The machine of a change that renames the tool's binary's root from
/// `src/main.rs` to `src/program.rs` and names it in a `[[bin]] path`, as
/// `cargo metadata` then describes it. The base's `main.rs` declares
/// `mod planted;`, whose file, which the change does not touch, holds one
/// test; the new root declares each of `declares`.
fn binary_renamed(declares: &[&str]) -> Fake {
    let mut scan = vec![
        read_at(&base(MAIN), "rust"),
        declared_at(&base(MAIN), "planted"),
        read_at(&head(PROGRAM), "rust"),
        read_at(&base(PLANTED), "rust"),
        test_at(&base(PLANTED), "rust-test", "sums", 1),
    ];
    for name in declares {
        scan.push(declared_at(&head(PROGRAM), name));
    }
    let built = metadata("0.13.6").replace(
        r#"{"name":"xtask","kind":["bin"]}"#,
        &format!(r#"{{"name":"xtask","kind":["bin"],"src_path":"/r/{PROGRAM}"}}"#),
    );
    repository(
        &format!("D\0{MAIN}\0A\0{PROGRAM}\0"),
        &[MAIN],
        &[PROGRAM],
        &[PLANTED],
        &scan,
    )
    .answering("cargo metadata", exits(0, &built))
}

/// A binary's root renamed by its `[[bin]] path` keeps the tests of the
/// files it declares.
///
/// Scenario: the change renames the binary's root `src/main.rs` to
/// `src/program.rs`, which `cargo metadata` names as the binary's source,
/// and both declare `mod planted;`; `src/planted.rs`, untouched, holds one
/// test.
///
/// Expected behavior:
/// - no finding and no failed tool: the root that cargo names declares the
///   file beside it, as the root that the change deletes did.
#[test]
fn a_binary_s_root_renamed_by_its_bin_path_keeps_the_tests_of_the_files_it_declares() {
    let fake = binary_renamed(&["planted"]);

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(run.out, NONE);
}

/// A `mod` line taken away beside a binary's root renamed by its
/// `[[bin]] path` takes the tests of its file.
///
/// Scenario: as the binary's root renamed, but `src/program.rs` does not
/// declare `mod planted;`.
///
/// Expected behavior:
/// - the test of `planted.rs` is one `TEST-016` finding, which names the
///   deleted root and the line that it held.
#[test]
fn a_mod_line_taken_away_beside_a_binary_s_root_renamed_by_its_bin_path_takes_its_tests() {
    let fake = binary_renamed(&[]);

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(
        run.out,
        [told(
            PLANTED,
            1,
            "sums",
            "deletes `tools/xtask/src/main.rs`, which declares `mod planted;`"
        )]
    );
}
