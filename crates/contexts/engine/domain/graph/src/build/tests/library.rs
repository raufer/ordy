// SPDX-License-Identifier: MIT OR Apache-2.0
//! The statements that name an external package of the standard library, counted by statement.

use crate::Builder;

/// A statement that names two packages of the standard library is counted once among the statements that name one, and so is a statement that names one of them beside a package that is not.
///
/// Scenario: a builder is given five statements of `app.py` as naming external packages: the one at line 1 names `os` and `sys`; the one at line 2 names `os` and `requests`; the one at line 3 names `requests`; the one at line 4 names `OS`; and the one at line 5 names `json`, given twice. A statement of `lib.py` at line 1 names `sys`.
///
/// Expected behavior:
/// - six statements name an external package;
/// - four of them name a package of the standard library: the first, the second and the fifth of `app.py`, and the one of `lib.py`;
/// - `os` is named by two statements, `sys` by two, `json` by one, `requests` by two and `OS` by one.
#[test]
fn a_statement_that_names_two_packages_of_the_standard_library_is_counted_once() {
    let mut builder = Builder::default();
    for (path, package, line) in [
        ("app.py", "os", 1),
        ("app.py", "sys", 1),
        ("app.py", "os", 2),
        ("app.py", "requests", 2),
        ("app.py", "requests", 3),
        ("app.py", "OS", 4),
        ("app.py", "json", 5),
        ("app.py", "json", 5),
        ("lib.py", "sys", 1),
    ] {
        builder.statement_entering(path, package, (line, 0));
    }

    let counted = builder.statements();

    assert_eq!(counted.external, 6);
    assert_eq!(counted.standard_library, 4);
    assert_eq!(
        counted.packages.into_iter().collect::<Vec<_>>(),
        [
            ("OS".to_owned(), 1),
            ("json".to_owned(), 1),
            ("os".to_owned(), 2),
            ("requests".to_owned(), 2),
            ("sys".to_owned(), 2),
        ]
    );
}

/// No statement is counted as naming a package of the standard library where none names one.
///
/// Scenario: a builder is given two statements of `app.py`, at lines 1 and 2, as naming the external packages `requests` and `numpy`.
///
/// Expected behavior:
/// - two statements name an external package;
/// - none names a package of the standard library.
#[test]
fn no_statement_is_counted_where_none_names_a_package_of_the_standard_library() {
    let mut builder = Builder::default();
    builder.statement_entering("app.py", "requests", (1, 0));
    builder.statement_entering("app.py", "numpy", (2, 0));

    let counted = builder.statements();

    assert_eq!(counted.external, 2);
    assert_eq!(counted.standard_library, 0);
}

/// A statement that names an external package by a dotted name is counted among the statements that name a package of the standard library where the name's import root, its first part, is of the standard library.
///
/// Scenario: a builder is given three statements of `app.py` as naming external packages by dotted names: the one at line 1 names `xml.dom`; the one at line 2 names `xml.dom` and `xml.sax`; and the one at line 3 names `vendor.os`, whose import root is `vendor` and whose last part alone is a name of the standard library.
///
/// Expected behavior:
/// - three statements name an external package;
/// - two of them name a package of the standard library: the first and the second;
/// - `xml` is named by two statements and `vendor` by one, each package counted by its import root.
#[test]
fn a_dotted_name_is_counted_for_the_standard_library_by_its_import_root() {
    let mut builder = Builder::default();
    for (package, line) in [
        ("xml.dom", 1),
        ("xml.dom", 2),
        ("xml.sax", 2),
        ("vendor.os", 3),
    ] {
        builder.statement_entering("app.py", package, (line, 0));
    }

    let counted = builder.statements();

    assert_eq!(counted.external, 3);
    assert_eq!(counted.standard_library, 2);
    assert_eq!(
        counted.packages.into_iter().collect::<Vec<_>>(),
        [("vendor".to_owned(), 1), ("xml".to_owned(), 2)]
    );
}
