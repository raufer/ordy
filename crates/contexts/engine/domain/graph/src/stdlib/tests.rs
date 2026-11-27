// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a name is of the standard library, by hand: names that every line holds, names that one line holds, names that none does, and near misses of a name.

use super::names::NAMES;
use super::standard_library;

/// A name that the list of any of the five release lines holds is of the standard library.
///
/// Scenario: the members are 14 names of `CPython`'s lists, as 10.5 of the page gives them and as the lists hold them: `os`, `typing` and `json`, which every line from 3.11 to 3.15 holds; `distutils`, `imp` and `asyncore`, which 3.11 alone holds; `lib2to3` and `cgi`, which 3.11 and 3.12 hold; `annotationlib`, which 3.14 and 3.15 hold; `profiling`, which 3.15 alone holds; `cProfile`, written with a capital; `_thread`, which opens with an underscore; and `__future__` and `zoneinfo`, the first and the last of the names in the order of their bytes.
///
/// Expected behavior:
/// - each of the 14 is of the standard library.
#[test]
fn a_name_that_the_list_of_any_of_the_five_lines_holds_is_of_the_standard_library() {
    let held = [
        "os",
        "typing",
        "json",
        "distutils",
        "imp",
        "asyncore",
        "lib2to3",
        "cgi",
        "annotationlib",
        "profiling",
        "cProfile",
        "_thread",
        "__future__",
        "zoneinfo",
    ];

    for name in held {
        assert!(standard_library(name), "{name}");
    }
}

/// A name that the list of no line holds is not of the standard library.
///
/// Scenario: the members are 9 names that none of `CPython`'s lists holds: `requests`, `yaml`, `numpy`, `setuptools` and `pip`, which are installed and never part of Python; `test` and `tests`, which a codebase names its own tests and `CPython`'s lists leave out; `__main__`, which names the program that runs; and `zzz`, which comes after every name of the lists.
///
/// Expected behavior:
/// - none of the 9 is of the standard library.
#[test]
fn a_name_that_the_list_of_no_line_holds_is_not_of_the_standard_library() {
    let others = [
        "requests",
        "yaml",
        "numpy",
        "setuptools",
        "pip",
        "test",
        "tests",
        "__main__",
        "zzz",
    ];

    for name in others {
        assert!(!standard_library(name), "{name}");
    }
}

/// A name is compared whole and letter for letter.
///
/// Scenario: the members are 10 near misses of `os` and of `cProfile`, two names of the standard library: `OS` and `Os`, of another case; `os2` and `o`, one letter more and one fewer; `os.path`, a dotted name; ` os` and `os `, with a space; the empty name; and `cprofile` and `CProfile`, each another case of `cProfile`.
///
/// Expected behavior:
/// - `os` and `cProfile` are of the standard library;
/// - none of the 10 near misses is.
#[test]
fn a_name_is_compared_whole_and_letter_for_letter() {
    let misses = [
        "OS", "Os", "os2", "o", "os.path", " os", "os ", "", "cprofile", "CProfile",
    ];

    assert!(standard_library("os"));
    assert!(standard_library("cProfile"));
    for name in misses {
        assert!(!standard_library(name), "{name:?}");
    }
}

/// Every name of the committed list is found, and the list holds each name once, in the order of its bytes.
///
/// Scenario: the members are the names that the crate commits, read from the list itself: the five lists of `CPython` joined, which its file states as 330 names. Each is asked of in turn, and each is compared with the one after it.
///
/// Expected behavior:
/// - the list holds 330 names;
/// - each name comes before the one after it, byte by byte, so none stands twice;
/// - each name is an identifier of ASCII letters, digits and underscores, with no dot;
/// - each name is of the standard library.
#[test]
fn every_name_of_the_committed_list_is_found_and_stands_once_in_its_order() {
    assert_eq!(NAMES.len(), 330);
    for pair in NAMES.windows(2) {
        assert!(pair[0].as_bytes() < pair[1].as_bytes(), "{pair:?}");
    }
    for name in NAMES {
        assert!(
            !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'),
            "{name}"
        );
        assert!(standard_library(name), "{name}");
    }
}
