// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of reading a file's syntax. An expected place comes from the
//! grammar of Python as its versions state it (PEP 810 for `lazy import`),
//! and an expected message from the parser's own text for it.

use super::{Kind, Python, Syntax, SyntaxError, read};

/// The public sample: a module in the grammar of Python 3.15.
const SAMPLE: &[u8] = include_bytes!("../../benches/sample/grammar.py");

/// What the parser says of a lazy import read under Python 3.14.
const LAZY_ON_314: &str =
    "Cannot use `lazy` import statement on Python 3.14 (syntax was added in Python 3.15)";

/// Returns the line and the kind of each place that `syntax` refuses, and
/// nothing for a valid file.
fn places(syntax: &Syntax) -> Vec<(usize, Kind)> {
    match syntax {
        Syntax::Invalid(errors) => errors
            .iter()
            .map(|error| (error.line, error.kind))
            .collect(),
        Syntax::Valid | Syntax::NotUtf8 { .. } => Vec::new(),
    }
}

/// A module in the grammar of Python 3.15 is valid under Python 3.15.
///
/// Scenario: the public sample, which holds a form of each version's grammar from 3.8 to 3.15, two lazy imports among them, is read under Python 3.15.
///
/// Expected behavior:
/// - the answer is that the file is valid.
#[test]
fn a_module_in_the_grammar_of_python_3_15_is_valid_under_it() {
    let syntax = read(SAMPLE, Python::new(3, 15));

    assert_eq!(syntax, Syntax::Valid);
}

/// A lazy import is unsupported syntax under Python 3.14, at its own line.
///
/// Scenario: the public sample, whose lines 10 and 11 are `lazy import json` and `lazy from collections import OrderedDict`, is read under Python 3.14, which has every other form that it holds.
///
/// Expected behavior:
/// - the answer is invalid, with two places of unsupported syntax, at lines 10 and 11 and nowhere else;
/// - each says that a lazy import is syntax that Python 3.15 added, in the parser's own words.
#[test]
fn a_lazy_import_is_unsupported_syntax_under_python_3_14_at_its_own_line() {
    let syntax = read(SAMPLE, Python::new(3, 14));

    let lazy = |line| SyntaxError {
        line,
        kind: Kind::Unsupported,
        message: LAZY_ON_314.to_owned(),
    };
    assert_eq!(
        places(&syntax),
        [(10, Kind::Unsupported), (11, Kind::Unsupported)]
    );
    assert_eq!(syntax, Syntax::Invalid(vec![lazy(10), lazy(11)]));
}

/// Text that no version's grammar admits is a syntax error at its line.
///
/// Scenario: a file whose first line is an assignment and whose second is `def f(:`, a parameter list that opens on a colon, is read under Python 3.15.
///
/// Expected behavior:
/// - the answer is invalid, and its first place is a syntax error on line 2;
/// - every place it gives is a syntax error, and none is unsupported syntax.
#[test]
fn text_that_no_version_s_grammar_admits_is_a_syntax_error_at_its_line() {
    let syntax = read(b"x = 1\ndef f(:\n    pass\n", Python::new(3, 15));

    let found = places(&syntax);
    assert_eq!(found.first(), Some(&(2, Kind::Error)));
    assert!(
        found.iter().all(|(_, kind)| *kind == Kind::Error),
        "{found:?}"
    );
}

/// Every place that the grammar refuses is given, in the order of the file's lines.
///
/// Scenario: a file holds a lazy import on line 1, an assignment on line 2 and `def f(:` on line 3, and is read under Python 3.14, so that the parser meets a place of unsupported syntax before a syntax error.
///
/// Expected behavior:
/// - the first place is the unsupported lazy import, on line 1;
/// - a syntax error on line 3 follows it;
/// - every place after the first is a syntax error, at line 3 or later.
#[test]
fn every_place_that_the_grammar_refuses_is_given_in_the_order_of_the_lines() {
    let syntax = read(b"lazy import os\nx = 1\ndef f(:\n", Python::new(3, 14));

    let found = places(&syntax);
    assert_eq!(found.first(), Some(&(1, Kind::Unsupported)));
    assert_eq!(found.get(1), Some(&(3, Kind::Error)));
    assert!(
        found
            .iter()
            .skip(1)
            .all(|(line, kind)| *line >= 3 && *kind == Kind::Error),
        "{found:?}"
    );
}

/// Bytes that are not UTF-8 are not read, and the answer names the first such byte.
///
/// Scenario: a file of six bytes of ASCII, `x = 1` and a line feed, then the byte `0xFF`, which no text in UTF-8 holds, is read under Python 3.15.
///
/// Expected behavior:
/// - the answer is that the file is not UTF-8 from offset 6.
#[test]
fn bytes_that_are_not_utf_8_are_not_read_and_the_first_such_byte_is_named() {
    let syntax = read(b"x = 1\n\xff\n", Python::new(3, 15));

    assert_eq!(syntax, Syntax::NotUtf8 { offset: 6 });
}

/// The parser admits a lazy import inside a function, which Python refuses where it compiles.
///
/// Scenario: a file whose function holds `lazy import json` is read under Python 3.15: PEP 810 permits a lazy import at a module's top alone, so Python 3.15 refuses the file, and a parser that reads how a statement is written and not where it stands admits it.
///
/// Expected behavior:
/// - the answer is that the file is valid, which is what the parser can see and no more.
#[test]
fn the_parser_admits_a_lazy_import_inside_a_function() {
    let syntax = read(b"def load():\n    lazy import json\n", Python::new(3, 15));

    assert_eq!(syntax, Syntax::Valid);
}

/// Each line end of Python ends one line, alone or mixed with the others.
///
/// Scenario: the members are four files whose last line holds `= =`, which no grammar admits: three lines that each end in `\n`, three that each end in `\r\n`, three that each end in a bare `\r`, and four whose lines end in `\n`, `\r\n`, `\r` and `\n`; each is read under Python 3.15, whose language reference says that each of the three sequences ends one physical line.
///
/// Expected behavior:
/// - the first place of each of the three-line files is a syntax error on line 3;
/// - the first place of the mixed file is a syntax error on line 4.
#[test]
fn each_line_end_of_python_ends_one_line_alone_or_mixed() {
    let files: [(&[u8], usize); 4] = [
        (b"x = 1\ny = 2\nz = = 3\n", 3),
        (b"x = 1\r\ny = 2\r\nz = = 3\r\n", 3),
        (b"x = 1\ry = 2\rz = = 3\r", 3),
        (b"x = 1\ny = 2\r\nw = 3\rz = = 4\n", 4),
    ];

    for (file, line) in files {
        let found = places(&read(file, Python::new(3, 15)));
        assert_eq!(found.first(), Some(&(line, Kind::Error)), "{file:?}");
    }
}

/// A place at the end of a file is on its last line, as Python reports it.
///
/// Scenario: the members are three files of two lines whose second line, `y = (`, leaves a bracket open to the end of the file: one that ends in a line end, one that does not, and one that opens with the byte order mark of UTF-8 and ends in a line end; each is read under Python 3.15, which reports the open bracket on line 2.
///
/// Expected behavior:
/// - each file has at least one place;
/// - every place of each file is a syntax error on line 2, and none is on a line that the file does not have.
#[test]
fn a_place_at_the_end_of_a_file_is_on_its_last_line() {
    let files: [&[u8]; 3] = [
        b"x = 1\ny = (\n",
        b"x = 1\ny = (",
        b"\xef\xbb\xbfx = 1\ny = (\n",
    ];

    for file in files {
        let found = places(&read(file, Python::new(3, 15)));
        assert!(!found.is_empty(), "{file:?}");
        assert!(
            found.iter().all(|place| *place == (2, Kind::Error)),
            "{file:?}: {found:?}"
        );
    }
}
