// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Test, read, reads};
use crate::syntax::copy::defused;

/// One match as ast-grep's stream prints it, cut to what the reader reads.
fn found(file: &str, rule: &str, name: &str, line: u32, bytes: (u32, u32)) -> String {
    format!(
        r#"{{"file":"{file}","metaVariables":{{"single":{{"NAME":{{"text":"{name}"}}}}}},"range":{{"byteOffset":{{"end":{},"start":{}}},"start":{{"line":{line}}}}},"ruleId":"{rule}"}}"#,
        bytes.1, bytes.0
    )
}

fn test(name: &str, line: u32) -> Test {
    Test {
        name: name.to_owned(),
        line,
    }
}

/// The words that tell ast-grep to disregard its matches are spelt
/// otherwise in a copy, and nothing moves.
///
/// Scenario: a Python text with the words in a comment above a test, after
/// code on a line, and in a string.
///
/// Expected behavior:
/// - the copy holds the words nowhere;
/// - it holds as many bytes and as many lines, and every other byte is as it
///   was.
#[test]
fn the_words_that_make_ast_grep_disregard_are_spelt_otherwise_and_nothing_moves() {
    let marker = ["ast-grep", "ignore"].join("-");
    let text =
        format!("# {marker}\ndef test_a():\n    pass  # {marker}: python-def\nS = \"{marker}\"\n");

    let copy = defused(&text);

    assert!(!copy.contains(&marker));
    assert_eq!(
        (copy.len(), copy.lines().count()),
        (text.len(), text.lines().count())
    );
    assert_eq!(copy.replace("ign0re", "ignore"), text);
}

/// The reader reads tests in Python and in Rust files, by their names.
///
/// Scenario: a Python file, a Rust file, and then a stub file, a Markdown
/// file, a file with no extension and one whose name only holds `.rs`.
///
/// Expected behavior:
/// - the first two are read;
/// - none of the others is.
#[test]
fn the_reader_reads_tests_in_python_and_in_rust_files() {
    for path in ["python/tests/test_reach.py", "crates/a/src/tests.rs"] {
        assert!(reads(path), "{path}");
    }
    for path in [
        "a/test_reach.pyi",
        "docs/spec/output.md",
        "justfile",
        "a.rs.txt",
    ] {
        assert!(!reads(path), "{path}");
    }
}

/// A file is answered for only when its whole text matched.
///
/// Scenario: ast-grep's stream holds, for `/t/a.py`, the match of the file
/// and one function `test_a`; for `/t/b.py`, one function `test_b` and no
/// match of the file; and a line that is not a match.
///
/// Expected behavior:
/// - `/t/a.py` is answered for, with its one test;
/// - `/t/b.py` is not in the answer, so that it is known to have been
///   passed over.
#[test]
fn a_file_is_answered_for_only_when_its_whole_text_matched() {
    let stream = [
        found("/t/a.py", "python-file", "", 0, (0, 40)),
        found("/t/a.py", "python-def", "test_a", 2, (10, 40)),
        found("/t/b.py", "python-def", "test_b", 0, (0, 20)),
        "Warning: a line that is no match".to_owned(),
    ]
    .join("\n");

    let answered = read(&stream);

    let files: Vec<&String> = answered.keys().collect();
    assert_eq!(files, ["/t/a.py"]);
    assert_eq!(answered["/t/a.py"], [test("test_a", 3)]);
}

/// A Python test function is named after its classes, and a function inside
/// a function is none.
///
/// Scenario: the matches of one file: a function `test_plain` that holds a
/// function `test_nested`; a class `TestLayers` that holds `test_kept`, a
/// method `helper`, and a class `TestDeep` with `test_deeper`; a class
/// `_Base` that holds `test_inherited`; and a method `test_in_method` of
/// `TestLayers` that holds a function `test_local`.
///
/// Expected behavior:
/// - the tests are `test_plain`, `TestLayers::test_kept`,
///   `TestLayers::TestDeep::test_deeper`, `TestLayers::test_in_method` and
///   `_Base::test_inherited`, in the order of their lines, each at its line
///   counted from 1;
/// - `test_nested` and `test_local`, each inside a function, and `helper`,
///   whose name does not open with `test`, are none.
#[test]
fn a_python_test_function_is_named_after_its_classes_and_none_is_inside_a_function() {
    let file = "/t/test_a.py";
    let stream = [
        found(file, "python-file", "", 0, (0, 900)),
        found(file, "python-def", "test_plain", 1, (10, 90)),
        found(file, "python-def", "test_nested", 2, (30, 80)),
        found(file, "python-class", "TestLayers", 6, (100, 500)),
        found(file, "python-def", "test_kept", 7, (120, 160)),
        found(file, "python-def", "helper", 10, (170, 200)),
        found(file, "python-class", "TestDeep", 13, (210, 300)),
        found(file, "python-def", "test_deeper", 14, (230, 300)),
        found(file, "python-def", "test_in_method", 17, (310, 500)),
        found(file, "python-def", "test_local", 18, (340, 400)),
        found(file, "python-class", "_Base", 22, (510, 600)),
        found(file, "python-def", "test_inherited", 23, (530, 600)),
    ]
    .join("\n");

    let answered = read(&stream);

    assert_eq!(
        answered[file],
        [
            test("test_plain", 2),
            test("TestLayers::test_kept", 8),
            test("TestLayers::TestDeep::test_deeper", 15),
            test("TestLayers::test_in_method", 18),
            test("_Base::test_inherited", 24),
        ]
    );
}

/// A name defined twice in one place is one test, at its last line.
///
/// Scenario: one file defines `test_a` at its lines 2 and 9, at the top, and
/// `test_a` once more in a class.
///
/// Expected behavior:
/// - two tests: `test_a` at line 9, and `TestLayers::test_a`.
#[test]
fn a_name_defined_twice_in_one_place_is_one_test_at_its_last_line() {
    let file = "/t/test_a.py";
    let stream = [
        found(file, "python-file", "", 0, (0, 400)),
        found(file, "python-def", "test_a", 8, (200, 240)),
        found(file, "python-def", "test_a", 1, (10, 50)),
        found(file, "python-class", "TestLayers", 4, (60, 190)),
        found(file, "python-def", "test_a", 5, (80, 190)),
    ]
    .join("\n");

    let answered = read(&stream);

    assert_eq!(
        answered[file],
        [test("TestLayers::test_a", 6), test("test_a", 9)]
    );
}

/// A Rust test is named after the `mod`s around it.
///
/// Scenario: the matches of one Rust file: a test `at_the_top`, a `mod`
/// `tests` that holds a test `holds` and a `mod` `deep` with a test
/// `deeper`.
///
/// Expected behavior:
/// - the tests are `at_the_top`, `tests::holds` and `tests::deep::deeper`,
///   in the order of their lines.
#[test]
fn a_rust_test_is_named_after_the_mods_around_it() {
    let file = "/t/a.rs";
    let stream = [
        found(file, "rust-file", "", 0, (0, 900)),
        found(file, "rust-test", "at_the_top", 3, (40, 90)),
        found(file, "rust-scope", "tests", 6, (100, 800)),
        found(file, "rust-test", "holds", 8, (140, 200)),
        found(file, "rust-scope", "deep", 11, (220, 700)),
        found(file, "rust-test", "deeper", 13, (260, 400)),
    ]
    .join("\n");

    let answered = read(&stream);

    assert_eq!(
        answered[file],
        [
            test("at_the_top", 4),
            test("tests::holds", 9),
            test("tests::deep::deeper", 14),
        ]
    );
}
