// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which `mod` lines count, on the fake machine: only a line that stands in
//! the file itself, on both sides; and no line of a file where cargo runs
//! no test.

use super::NONE;
use super::copies::{path_at, skip_on};
use super::declared::{GONE, LINE, repository, told};
use super::reader::{base, declared_at, head};
use crate::fake::{exits, run, tool_lines};
use crate::syntax::{read_at, test_at};

/// ast-grep's answer that the `mod` line of [`declared_at`] stands
/// somewhere other than in the file itself.
fn deep_at(copy: &str) -> String {
    format!(
        r#"{{"file":"{copy}","range":{{"byteOffset":{{"end":30,"start":20}},"start":{{"line":4}}}},"ruleId":"rust-deep"}}"#
    )
}

const LIB: &str = "tools/xtask/src/lib.rs";

/// A `mod` line moved into a `mod` with a body is taken away.
///
/// Scenario: the base's `lib.rs` declares `mod tests;` in the file itself,
/// and the change's declares it inside a `mod` with a body; `tests.rs`,
/// which the change does not touch, holds one test.
///
/// Expected behavior:
/// - the test of `tests.rs` is one finding, which says that the change
///   removes the line: a nested line of its name is no line of the file.
#[test]
fn a_mod_line_moved_into_a_mod_with_a_body_is_taken_away() {
    let tests = "tools/xtask/src/tests.rs";
    let scan = [
        read_at(&head(LIB), "rust"),
        declared_at(&head(LIB), "tests"),
        deep_at(&head(LIB)),
        read_at(&base(LIB), "rust"),
        declared_at(&base(LIB), "tests"),
        read_at(&base(tests), "rust"),
        test_at(&base(tests), "rust-test", "one", 1),
    ];
    let fake = repository(&format!("M\0{LIB}\0"), &[LIB], &[LIB], &[tests], &scan);

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(
        run.out,
        [told(
            tests,
            1,
            "one",
            "removes `mod tests;` from `tools/xtask/src/lib.rs`"
        )]
    );
}

/// The file `a.rs`, deleted, which declares `mod t;`, and the file that
/// line names, which holds one test and which no change touches.
const A: &str = "tools/xtask/src/a.rs";
const T: &str = "tools/xtask/src/a/t.rs";

/// The finding for the test of [`T`] when [`A`] is deleted.
fn orphaned() -> String {
    told(
        T,
        2,
        "far",
        "deletes `tools/xtask/src/a.rs`, which declares `mod t;`",
    )
}

/// A nested line declares nothing.
///
/// Scenario: the change deletes `a.rs`, which declares `mod t;`, and writes
/// in `lib.rs`, inside a `mod` with a body, a `mod t;` whose `#[path]`
/// names the same file, `a/t.rs`.
///
/// Expected behavior:
/// - the test of `a/t.rs` is one finding: the nested line keeps no file.
#[test]
fn a_nested_line_declares_nothing() {
    let scan = [
        read_at(&base(A), "rust"),
        declared_at(&base(A), "t"),
        read_at(&head(LIB), "rust"),
        declared_at(&head(LIB), "t"),
        deep_at(&head(LIB)),
        path_at(&head(LIB), 0, 8),
        read_at(&base(LIB), "rust"),
        read_at(&base(T), "rust"),
        test_at(&base(T), "rust-test", "far", 2),
    ];
    let fake = repository(
        &format!("D\0{A}\0M\0{LIB}\0"),
        &[A, LIB],
        &[LIB],
        &[T],
        &scan,
    )
    .with_file(&format!("/r/{LIB}"), "\"a/t.rs\"\n");

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(run.out, [orphaned()]);
}

/// A line of the file itself is held to the base's line of the file itself,
/// and to no nested one.
///
/// Scenario: the change deletes `a.rs`, which declares `mod t;`. In
/// `lib.rs` the base holds, inside a `mod` with a body, a `mod t;` under
/// `#[cfg(any())]` whose `#[path]` names `a/t.rs`; the change holds that
/// line, under the same skip, in the file itself.
///
/// Expected behavior:
/// - the test of `a/t.rs` is one finding: the line of the file itself
///   stands under a skip that no line of the file itself held at the base,
///   so it keeps no file.
#[test]
fn a_line_of_the_file_itself_is_held_to_the_base_s_line_of_the_file_itself() {
    let text = "#[cfg(any())]\n\"a/t.rs\"\n";
    let scan = [
        read_at(&base(A), "rust"),
        declared_at(&base(A), "t"),
        read_at(&base(LIB), "rust"),
        declared_at(&base(LIB), "t"),
        deep_at(&base(LIB)),
        path_at(&base(LIB), 14, 22),
        skip_on(&base(LIB), 0, 13, (20, 30)),
        read_at(&head(LIB), "rust"),
        declared_at(&head(LIB), "t"),
        path_at(&head(LIB), 14, 22),
        skip_on(&head(LIB), 0, 13, (20, 30)),
        read_at(&base(T), "rust"),
        test_at(&base(T), "rust-test", "far", 2),
    ];
    let fake = repository(
        &format!("D\0{A}\0M\0{LIB}\0"),
        &[A, LIB],
        &[LIB],
        &[T],
        &scan,
    )
    .answering("git show", exits(0, text))
    .with_file(&format!("/r/{LIB}"), text);

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(run.out, [orphaned()]);
}

/// An example declares nothing, whether the change adds it or the base
/// holds it: cargo runs no test of an example.
///
/// Scenario: the change deletes `o/tests/mod.rs`, which declares
/// `mod line;`, and adds `examples/adopt.rs`, a target's root by its place,
/// which declares the same file under a `#[path]`; then the same, where the
/// base holds the example and the change writes the line in it.
///
/// Expected behavior:
/// - each time, the test of `o/tests/line.rs` is one finding: the example's
///   line keeps no file.
#[test]
fn an_example_declares_nothing_whether_the_change_adds_it_or_the_base_holds_it() {
    let adopt = "tools/xtask/examples/adopt.rs";
    let mut scan = vec![
        read_at(&base(GONE), "rust"),
        declared_at(&base(GONE), "line"),
        read_at(&head(adopt), "rust"),
        declared_at(&head(adopt), "line"),
        path_at(&head(adopt), 0, 24),
        read_at(&base(LINE), "rust"),
        test_at(&base(LINE), "rust-test", "reads", 1),
    ];
    let text = "\"../src/o/tests/line.rs\"\n";
    let added = repository(
        &format!("A\0{adopt}\0D\0{GONE}\0"),
        &[GONE],
        &[adopt],
        &[LINE],
        &scan,
    )
    .with_file(&format!("/r/{adopt}"), text);
    scan.push(read_at(&base(adopt), "rust"));
    let held = repository(
        &format!("M\0{adopt}\0D\0{GONE}\0"),
        &[adopt, GONE],
        &[adopt],
        &[LINE],
        &scan,
    )
    .with_file(&format!("/r/{adopt}"), text);

    for fake in [added, held] {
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
}
