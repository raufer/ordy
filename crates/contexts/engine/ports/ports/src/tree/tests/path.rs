// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a path is taken, refused, ordered and written.

use super::given::path;
use crate::tree::{TreeError, TreePath};

/// A path from the tree's top is taken as its bytes.
///
/// Scenario: `pkg/sub/mod.py`, and the one name `README.md`, are each given as a path.
///
/// Expected behavior:
/// - each is taken, and gives back the bytes and the text that it was given.
#[test]
fn a_path_from_the_top_is_taken_as_its_bytes() {
    for text in ["pkg/sub/mod.py", "README.md"] {
        let taken = TreePath::new(text).expect("a path from the top is taken");

        assert_eq!(
            (taken.as_bytes(), taken.text()),
            (text.as_bytes(), Some(text)),
            "{text}"
        );
    }
}

/// Bytes that name no place inside a tree are refused as outside it.
///
/// Scenario: the members are thirteen spellings, written out here: no bytes at all; a path from the file system's top; one that ends with `/`; one with an empty part; `.` alone, as the first part, in the middle and as the last part; `..` alone, as the first part, in the middle and as the last part; and one that holds a NUL byte.
///
/// Expected behavior:
/// - each is refused as outside the tree, with the bytes that were given.
#[test]
fn bytes_that_name_no_place_inside_a_tree_are_refused_as_outside_it() {
    let spellings: [&[u8]; 13] = [
        b"",
        b"/etc/passwd",
        b"pkg/",
        b"pkg//mod.py",
        b".",
        b"./mod.py",
        b"pkg/./mod.py",
        b"pkg/.",
        b"..",
        b"../mod.py",
        b"pkg/../../etc/passwd",
        b"pkg/..",
        b"pkg/\0.py",
    ];

    for spelling in spellings {
        let refusal = TreePath::new(spelling);

        assert_eq!(
            refusal,
            Err(TreeError::Outside {
                path: spelling.to_vec()
            }),
            "{}",
            spelling.escape_ascii()
        );
    }
}

/// A name that only resembles a climb is a name like any other.
///
/// Scenario: `...`, `..py` and `pkg/.hidden` are each given as a path: none has a part that is `.` or `..`.
///
/// Expected behavior:
/// - each is taken.
#[test]
fn a_name_that_only_resembles_a_climb_is_taken() {
    for text in ["...", "..py", "pkg/.hidden"] {
        assert_eq!(
            TreePath::new(text).map(|taken| taken.as_bytes().to_vec()),
            Ok(text.as_bytes().to_vec()),
            "{text}"
        );
    }
}

/// A name that only one system reads as leaving a folder is a path.
///
/// Scenario: the members are four names that a history can hold and that Windows reads as a climb, a drive or another root: a part `..\x`, a drive `C:\x`, two leading backslashes and a server, and a part `a\..\b`. Each is given as a path.
///
/// Expected behavior:
/// - each is taken as one part, with the bytes that were given: the type's promise is by `/` alone.
#[test]
fn a_name_that_only_one_system_reads_as_leaving_a_folder_is_a_path() {
    for text in [r"..\x", r"C:\x", r"\\server\share", r"a\..\b"] {
        assert_eq!(
            TreePath::new(text).map(|taken| taken.as_bytes().to_vec()),
            Ok(text.as_bytes().to_vec()),
            "{text}"
        );
    }
}

/// A path that is not UTF-8 is named by its bytes, and has no text.
///
/// Scenario: the bytes `pkg/caf`, `0xE9`, `.py`, a name in Latin-1, are given as a path.
///
/// Expected behavior:
/// - the path is taken, and gives back the same bytes;
/// - it has no text;
/// - it is written for a person as `pkg/caf\xe9.py`.
#[test]
fn a_path_that_is_not_utf_8_is_named_by_its_bytes_and_has_no_text() {
    let bytes = b"pkg/caf\xe9.py";

    let taken = TreePath::new(bytes.as_slice()).expect("bytes that are not UTF-8 are a path");

    assert_eq!(taken.as_bytes(), bytes);
    assert_eq!(taken.text(), None);
    assert_eq!(taken.to_string(), r"pkg/caf\xe9.py");
}

/// Two different paths are never written alike.
///
/// Scenario: two paths are written for a person: the bytes `a` and `0xFF`, and the text of four letters after `a`, a backslash, `x`, `f` and `f`, which is what the first is written as.
///
/// Expected behavior:
/// - the first is written as `a\xff`;
/// - the second is written with its backslash as two, `a\\xff`, and as its debug form in backticks.
#[test]
fn two_different_paths_are_never_written_alike() {
    let byte = TreePath::new(b"a\xff".as_slice()).expect("bytes that are not UTF-8 are a path");
    let text = path(r"a\xff");

    assert_eq!(byte.to_string(), r"a\xff");
    assert_eq!(
        (text.to_string(), format!("{text:?}")),
        (r"a\\xff".to_owned(), r"`a\\xff`".to_owned())
    );
}

/// Paths are ordered byte by byte, which for text is code point by code point.
///
/// Scenario: four paths are sorted: `a/b`, `a.py`, `a-b` and `é`, whose first bytes after `a` are `/` (0x2F), `.` (0x2E) and `-` (0x2D), and whose last opens with 0xC3.
///
/// Expected behavior:
/// - the order is `a-b`, `a.py`, `a/b`, `é`.
#[test]
fn paths_are_ordered_byte_by_byte() {
    let mut paths = vec![path("a/b"), path("a.py"), path("a-b"), path("é")];

    paths.sort();

    assert_eq!(paths, [path("a-b"), path("a.py"), path("a/b"), path("é")]);
}
