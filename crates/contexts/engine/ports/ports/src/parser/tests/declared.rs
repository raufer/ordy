// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the encoding that a file declares, each case written out
//! with what the published form gives for it.

use crate::parser::declared_encoding;

/// A declaration is read on a file's first line, and on its second under a line that holds a comment or nothing.
///
/// Scenario: the members are fifteen files that each declare an encoding by the published form. On the first line: `coding:` and the name; the name between `-*-`; an editor's `fileencoding=`; a tab after the colon; a dot at the name's end; a name of sixteen characters; two `coding` on one line, of which the first is followed by a colon and a name; the word `coding` once followed by a space, and then once by `=` and a name; a form feed before the comment; spaces before it; and a byte order mark before it. On the second line: under a program line; under a line of no characters; under a line of spaces and a tab; and under a comment whose bytes are not UTF-8.
///
/// Expected behavior:
/// - each gives the name that it writes, whole and as written.
#[test]
fn a_declaration_is_read_on_the_first_line_and_on_the_second_under_a_comment_or_nothing() {
    let members: [(&[u8], &str); 15] = [
        (b"# coding: latin-1\nimport os\n", "latin-1"),
        (b"# -*- coding: latin-1 -*-\n", "latin-1"),
        (b"# vim: set fileencoding=latin-1 :\n", "latin-1"),
        (b"# coding:\tLatin_1\n", "Latin_1"),
        (b"# coding: latin-1.\n", "latin-1."),
        (b"# coding: latin-1-and-more\n", "latin-1-and-more"),
        (b"# coding: coding=latin-1\n", "coding"),
        (b"# coding latin-1, coding=cp1252\n", "cp1252"),
        (b"\x0c# coding: latin-1\n", "latin-1"),
        (b"   # coding: latin-1\n", "latin-1"),
        (b"\xef\xbb\xbf# coding: latin-1\n", "latin-1"),
        (
            b"#!/usr/bin/env python\n# coding=iso-8859-15\n",
            "iso-8859-15",
        ),
        (b"\n# coding: latin-1\n", "latin-1"),
        (b"  \t\n# coding: latin-1\n", "latin-1"),
        (b"# \xe9\n# coding: latin-1\n", "latin-1"),
    ];

    for (file, name) in members {
        assert_eq!(
            declared_encoding(file),
            Some(name),
            "{}",
            file.escape_ascii()
        );
    }
}

/// No declaration is read where the form is not met.
///
/// Scenario: the members are a file of no bytes, and twelve files that write `latin-1` and declare nothing by the published form. The name stands on the second line under a line of code; on the third line under two comments; in a string that holds a `#`; in a comment after code on its line; in a comment with no word `coding`; after `coding` with no colon; after `coding:` and a form feed; after `coding:` and a line's end; after `coding :`, a space before the colon; under a vertical tab before the comment; under a first line that names it not at all while the second line is code; and after `Coding:`, written with a capital.
///
/// Expected behavior:
/// - each gives nothing.
#[test]
fn no_declaration_is_read_where_the_form_is_not_met() {
    let members: [&[u8]; 13] = [
        b"",
        b"import os\n# coding: latin-1\n",
        b"# a\n# b\n# coding: latin-1\n",
        b"x = '# coding: latin-1'\n",
        b"x = 1  # coding: latin-1\n",
        b"# written in latin-1 once\n",
        b"# coding latin-1\n",
        b"# coding:\x0clatin-1\n",
        b"# coding:\nlatin-1\n",
        b"# coding : latin-1\n",
        b"\x0b# coding: latin-1\n",
        b"# a\nx = 'latin-1'\n# coding: latin-1\n",
        b"# Coding: latin-1\n",
    ];

    for file in members {
        assert_eq!(declared_encoding(file), None, "{}", file.escape_ascii());
    }
}

/// A line ends at a line feed, at a carriage return, and at the two together.
///
/// Scenario: the members are six files whose lines end otherwise than by a line feed alone. With carriage returns: a declaration on the second line; on the third; and on the fourth under code. With a carriage return and a line feed together: a declaration on the second line, and on the third. And a first line that is ended by a line feed and then a carriage return, which are two ends, so that the declaration after them stands on the third line.
///
/// Expected behavior:
/// - the two declarations on a second line give `latin-1`;
/// - each of the four others gives nothing.
#[test]
fn a_line_ends_at_a_line_feed_at_a_carriage_return_and_at_the_two_together() {
    let members: [(&[u8], Option<&str>); 6] = [
        (b"# a\r# coding: latin-1\rx = 1\r", Some("latin-1")),
        (b"# a\r# b\r# coding: latin-1\r", None),
        (b"import os\rimport sys\rx = 1\r# coding: latin-1\r", None),
        (b"# a\r\n# coding: latin-1\r\n", Some("latin-1")),
        (b"# a\r\n# b\r\n# coding: latin-1\r\n", None),
        (b"# a\n\r# coding: latin-1\n", None),
    ];

    for (file, declared) in members {
        assert_eq!(declared_encoding(file), declared, "{}", file.escape_ascii());
    }
}

/// A file that declares UTF-8 declares no other encoding, under each name that is held for UTF-8.
///
/// Scenario: the members are fourteen names, each declared on a file's first line as `# coding:` and the name. Twelve are names of UTF-8 that are held: `utf-8`, `UTF-8`, `utf_8`, `Utf_8`, `utf8`, `UTF8`, `u8`, `utf`, `cp65001`, `utf8-sig`, `utf8_sig`, and `utf-8-unix`, which opens with `utf-8-`. Two are near them and are other encodings: `utf-16`, and `utf-80`, which opens with `utf-8` and not with `utf-8-`. Beside them, a file whose first line declares `utf-8` and whose second declares `latin-1`, and a file with a byte order mark before a declaration of `utf-8`.
///
/// Expected behavior:
/// - each of the twelve names of UTF-8 gives nothing, and so do the two files beside them;
/// - `utf-16` and `utf-80` each give their name.
#[test]
fn a_file_that_declares_utf_8_declares_no_other_encoding() {
    let utf_8 = [
        "utf-8",
        "UTF-8",
        "utf_8",
        "Utf_8",
        "utf8",
        "UTF8",
        "u8",
        "utf",
        "cp65001",
        "utf8-sig",
        "utf8_sig",
        "utf-8-unix",
    ];
    let others = ["utf-16", "utf-80"];
    let declaring = |name: &str| format!("# coding: {name}\nx = 1\n");

    for name in utf_8 {
        assert_eq!(
            declared_encoding(declaring(name).as_bytes()),
            None,
            "{name}"
        );
    }
    for name in others {
        let file = declaring(name);
        assert_eq!(declared_encoding(file.as_bytes()), Some(name), "{name}");
    }
    assert_eq!(
        declared_encoding(b"# coding: utf-8\n# coding: latin-1\n"),
        None
    );
    assert_eq!(declared_encoding(b"\xef\xbb\xbf# coding: utf-8\n"), None);
}
