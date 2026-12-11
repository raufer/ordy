// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a test's strings and declarations load through pytest's basedirs: a bare name read through the test's own basedir and through another, and the open start of a folded string read through its own (2.82 of `docs/spec/graph.md`).

use super::{Owned, built_of, edge, edges_in, folded, literal, nothing, open, pragma};
use crate::{Certainty, Loads};

/// The files of two folders of tests with no `__init__.py`, each a
/// basedir with a conftest and a helper `helpers.py`, the first with a
/// test and a package of plugins.
const PATHS: [&str; 7] = [
    "tests/conftest.py",
    "tests/helpers.py",
    "tests/plugins/__init__.py",
    "tests/plugins/x.py",
    "tests/test_a.py",
    "other/tests/conftest.py",
    "other/tests/helpers.py",
];

/// A test's literal and declaration of a bare name are read through its own basedir and through another, keeping their mechanisms, and the open start of a folded string through its own; a file that stands in no basedir reads the same name on the roots alone.
///
/// Scenario: under the top as the one root, given, `tests/test_a.py` holds the literal `helpers.make` on line 3 and `helpers` on line 4, `# ordy: loads(helpers, helpers.nothing)` on line 5, and on line 6 a folded string whose open start is `plugins.`; `app.py`, at the top, holds the literal `helpers` on line 1. The edges from both files, and the missing names of the declarations, are read.
///
/// Expected behavior:
/// - `tests/test_a.py` has a possible edge by `string` to `tests/helpers.py` on line 3, the least of the lines whose literals name it, and on line 4 to `other/tests/helpers.py`, whose basedir gives a file for `helpers` and not for `helpers.make`;
/// - it has an edge by `declared` to `tests/helpers.py`, certain, and to `other/tests/helpers.py`, possible, each on line 5;
/// - it has a possible edge by `string` on line 6 to `tests/plugins/__init__.py` and to `tests/plugins/x.py`, the files beneath the package that its own basedir gives for the open start;
/// - no declared name is missing: `helpers.nothing`, read through the test's own basedir, is no missing name;
/// - beside these, it has only its edge by `conftest` to `tests/conftest.py`, of pytest's loading;
/// - `app.py`, which stands in no basedir, has no edge, the roots giving nothing for `helpers`.
#[test]
fn a_test_s_strings_and_declarations_are_read_through_the_basedirs() {
    let mut test = nothing();
    test.strings = vec![
        literal("helpers.make", 3, None),
        literal("helpers", 4, None),
    ];
    test.pragmas = vec![pragma("ordy", "loads", &["helpers", "helpers.nothing"], 5)];
    test.folded = vec![folded(None, open("plugins."), 6)];
    let mut app = nothing();
    app.strings = vec![literal("helpers", 1, None)];
    let says = [("tests/test_a.py", &test)];

    let builder = built_of(&PATHS, &app, &says);
    let edges = edges_in(&PATHS, &app, &says, "tests/test_a.py");

    let string = |to, line| edge(to, "string", Certainty::Possible, Loads::AtImport, line);
    let declared = |to, certainty| edge(to, "declared", certainty, Loads::AtImport, 5);
    let mut expected: Vec<Owned> = vec![
        string("tests/helpers.py", 3),
        string("other/tests/helpers.py", 4),
        declared("tests/helpers.py", Certainty::Certain),
        declared("other/tests/helpers.py", Certainty::Possible),
        string("tests/plugins/__init__.py", 6),
        string("tests/plugins/x.py", 6),
        edge(
            "tests/conftest.py",
            "conftest",
            Certainty::Certain,
            Loads::AtImport,
            0,
        ),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
    assert_eq!(builder.declarations().missing, []);
    assert_eq!(edges_in(&PATHS, &app, &says, "app.py"), []);
}
