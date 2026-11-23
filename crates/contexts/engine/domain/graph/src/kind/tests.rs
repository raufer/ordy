// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's kind read from its path, by hand: each of the three that make a test file, and each near miss.

use super::{Kind, kind};

/// A file is a test file by its name or by a folder `tests` on its path, and a source file otherwise.
///
/// Scenario: the members are 13 paths that make a test file and 22 that make none. A test file by its name: `conftest.py`, at the top and in a folder; `test_a.py` and `a_test.py`, at the top and beside source; `test_`, a name that is the opening alone; `_test.py`, a name that is the ending alone; and `test_data.json`, of another ending. A test file by a folder `tests`: a helper and a package's `__init__.py` under one, a file of data in a folder inside one, and a file under `tests` at the top. No test file: `ledger.py`; a file named `tests.py`, `test.py`, `tests` and `conftest.pyi`; `mytest.py`, `atest_b.py`, `a_test.pyi`, `conftest_utils.py`, `core_testing.py` and `core_test.py.py`, where the shape stands elsewhere in the name or is not whole; `myconftest.py` and `.conftest.py`, whose names only end with `conftest.py`; `Test_a.py`, `a_Test.py`, `Conftest.py` and a folder `Tests`, each another case; folders `test`, `testing` and `tests2`; `tests_/a.py`, a folder whose name only opens with the word; and `unittests/a.py`, one whose name only ends with it.
///
/// Expected behavior:
/// - each of the 13 is a test file;
/// - each of the 22 is a source file.
#[test]
fn a_file_is_a_test_file_by_its_name_or_by_a_folder_tests_on_its_path() {
    let tests = [
        "conftest.py",
        "pkg/conftest.py",
        "test_a.py",
        "pkg/test_a.py",
        "a_test.py",
        "pkg/sub/a_test.py",
        "test_",
        "_test.py",
        "test_data.json",
        "pkg/tests/helpers.py",
        "pkg/tests/__init__.py",
        "pkg/tests/data/rows.csv",
        "tests/a.py",
    ];
    let sources = [
        "pkg/ledger.py",
        "pkg/tests.py",
        "test.py",
        "tests",
        "conftest.pyi",
        "mytest.py",
        "atest_b.py",
        "a_test.pyi",
        "conftest_utils.py",
        "core_testing.py",
        "core_test.py.py",
        "pkg/myconftest.py",
        "pkg/.conftest.py",
        "Test_a.py",
        "a_Test.py",
        "Conftest.py",
        "Tests/a.py",
        "test/a.py",
        "testing/a.py",
        "tests2/a.py",
        "tests_/a.py",
        "unittests/a.py",
    ];

    for path in tests {
        assert_eq!(kind(path), Kind::Test, "{path}");
    }
    for path in sources {
        assert_eq!(kind(path), Kind::Source, "{path}");
    }
}
