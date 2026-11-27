// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a name is of the standard library, by hand: names that every Python read holds, names that some held and later ones dropped, names that none held, and near misses of a name; and the committed names held, with the Pythons read, to the seal that the step printed.

use std::fmt::Write as _;

use super::names::{NAMES, READ};
use super::standard_library;

/// A name that a Python read has held is of the standard library, whichever held it, and stays so where a later one dropped it.
///
/// Scenario: the members are 14 names of `CPython`'s lists: `os`, `typing` and `json`, which Python 3.11 to Python 3.15 all hold; `distutils`, `imp` and `asyncore`, which Python 3.11 holds and Python 3.12 dropped; `lib2to3` and `cgi`, which Python 3.13 dropped; `annotationlib`, which came with Python 3.14; `profiling`, which came with Python 3.15; `cProfile`, written with a capital; `_thread`, which opens with an underscore; and `__future__` and `zoneinfo`, the first and the last of the names in the order of their bytes.
///
/// Expected behavior:
/// - each of the 14 is of the standard library.
#[test]
fn a_name_that_a_python_read_has_held_is_of_the_standard_library_and_stays_so() {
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

/// A name that no Python read has held is not of the standard library.
///
/// Scenario: the members are 10 names that none of the lists read holds: `requests`, `yaml`, `numpy`, `setuptools` and `pip`, which are installed and never part of Python; `test` and `tests`, which a codebase names its own tests, the first of which comes with Python though its lists leave it out; `binhex`, which Python 3.10 held last; `__main__`, which names the program that runs; and `zzz`, which comes after every name of the lists.
///
/// Expected behavior:
/// - none of the 10 is of the standard library.
#[test]
fn a_name_that_no_python_read_has_held_is_not_of_the_standard_library() {
    let others = [
        "requests",
        "yaml",
        "numpy",
        "setuptools",
        "pip",
        "test",
        "tests",
        "binhex",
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
/// Scenario: the members are the names that the crate commits, read from the list itself, which its step counts as 330. Each is asked of in turn, and each is compared with the one after it.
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

/// The committed names are the ones that the step printed for the Pythons read: together they hold the seal that it gave.
///
/// Scenario: the text that the step seals is made again from what the crate commits: one line that holds the newest final version read of each minor version, a space between two, then each name on a line of its own. It is sealed as `facts` seals bytes, by the first 8 bytes of its SHA-256, which the step prints as 16 hexadecimal digits.
///
/// Expected behavior:
/// - the minor versions read are Python 3.11, 3.12, 3.13, 3.14 and 3.15, in that order, the ones that 10.5 of the page names, each with one final version of its own;
/// - the seal is `6923f227387caa3f`, the one that the step printed with these names: a name that is not the step's, though it keeps its place and the count, gives another, and so does another version read.
#[test]
fn the_committed_names_and_the_pythons_read_hold_the_seal_that_the_step_printed() {
    let mut sealed = READ.join(" ");
    sealed.push('\n');
    for name in NAMES {
        sealed.push_str(name);
        sealed.push('\n');
    }

    let seal = facts::seal(&[sealed.as_bytes()])
        .iter()
        .fold(String::new(), |mut hex, byte| {
            // A `String` takes every write, so this cannot fail.
            let _ = write!(hex, "{byte:02x}");
            hex
        });

    let minors: Vec<&str> = READ
        .iter()
        .filter_map(|read| read.rsplit_once('.'))
        .map(|(minor, _)| minor)
        .collect();
    assert_eq!(minors, ["3.11", "3.12", "3.13", "3.14", "3.15"]);
    assert_eq!(seal, "6923f227387caa3f");
}
