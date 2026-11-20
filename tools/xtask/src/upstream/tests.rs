// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{test_file, watched};

/// A file under `upstream/`, a Rust file or a Python file wakes the lint.
///
/// Scenario: the ledger, a pin, a file of data of a copy, a source file of a
/// crate and a Python test are each the one changed path; then a hub, a
/// manifest and a file whose name only holds `upstream`.
///
/// Expected behavior:
/// - each of the first five is a path that the lint watches;
/// - none of the last three is.
#[test]
fn a_file_under_upstream_a_rust_file_or_a_python_file_wakes_the_lint() {
    for path in [
        "upstream/ledger.toml",
        "upstream/grimp/PIN.toml",
        "upstream/grimp/tests/assets/graph.json",
        "crates/formats/src/lib.rs",
        "python/tests/test_reach.py",
    ] {
        assert!(watched(path), "{path}");
    }
    for path in ["tools/AGENTS.md", "Cargo.toml", "docs/upstream/notes.md"] {
        assert!(!watched(path), "{path}");
    }
}

/// A test file is named `test_*.py` or `*_test.py`, as pytest reads them.
///
/// Scenario: a file of each of the two forms; then a Python file that is
/// neither, `conftest.py`, a name that opens with `test` and no `_`, a name
/// that ends with `test.py` and no `_`, and a file of the first form that is
/// not Python.
///
/// Expected behavior:
/// - the first two are test files;
/// - none of the others is.
#[test]
fn a_test_file_is_named_as_pytest_reads_them() {
    for name in ["test_graph.py", "graph_test.py"] {
        assert!(test_file(name), "{name}");
    }
    for name in [
        "graph.py",
        "conftest.py",
        "testgraph.py",
        "graphtest.py",
        "test_graph.json",
        "test_graph.pyi",
    ] {
        assert!(!test_file(name), "{name}");
    }
}
