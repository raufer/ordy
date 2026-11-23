// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the upstream tests of scanning show of reading a file, held in
//! this repository's form: a lazy import in each form of statement, a file
//! that writes a t-string, and which branches of an `if` on
//! `TYPE_CHECKING` are for types only. Which spellings of that test are
//! read is this repository's own, and `within.rs` holds it. The sources are written here, and
//! each expected value is Python's own reading of the statement.

use facts::{Guard, ParseStatus, Within};

use crate::given::{
    Stated, absolute, from, guard, import, imports, module, read, relative, stands,
};

/// Each form of import statement that is written `lazy` is a lazy import, in its form.
///
/// Scenario: a file writes `lazy` before each form of statement, one to a line from line 1: an `import` of a dotted module; an `import` of a module with a comment after it; a `from` of a dotted origin; a `from` of an origin of one name, in the branch of `if t.TYPE_CHECKING:`, on line 5; a `from` of one dot; a `from` of two dots and a module; and a `from` of two dots alone.
///
/// Expected behavior:
/// - the file is valid;
/// - each of the seven imports is lazy, and is read in its form as an import that is not lazy is: its module or its origin and name as written, at its statement's place;
/// - the one under `if t.TYPE_CHECKING:` stands in an `if`, since `t` is an alias, which is not followed, and the six others stand in nothing.
#[test]
fn each_form_of_import_written_lazy_is_a_lazy_import_in_its_form() {
    let source = "lazy import pkg.two\nlazy import outside.sub  # a comment after it\nlazy from pkg.one import green\nif t.TYPE_CHECKING:\n    lazy from pkg import three\nlazy from . import green\nlazy from ..two import yellow\nlazy from .. import three\n";

    let facts = read(source);

    let lazy = |imported, line, column, within| Stated {
        lazy: true,
        ..import(imported, line, column, within)
    };
    assert_eq!(facts.header.parse, ParseStatus::Valid);
    assert_eq!(
        imports(&facts),
        [
            lazy(module("pkg.two"), 1, 1, vec![]),
            lazy(module("outside.sub"), 2, 1, vec![]),
            lazy(from(absolute("pkg.one"), "green"), 3, 1, vec![]),
            lazy(from(absolute("pkg"), "three"), 5, 5, vec![guard(Guard::If)]),
            lazy(from(relative(1, None), "green"), 6, 1, vec![]),
            lazy(from(relative(2, Some("two")), "yellow"), 7, 1, vec![]),
            lazy(from(relative(2, None), "three"), 8, 1, vec![]),
        ]
    );
}

/// A file that writes a t-string is valid, and its imports are read.
///
/// Scenario: a file imports `pkg.two` on line 1 and assigns a t-string, a form of Python 3.14, on line 3, after a comment.
///
/// Expected behavior:
/// - the file is valid;
/// - its one import is the module `pkg.two`, at line 1.
#[test]
fn a_file_that_writes_a_t_string_is_valid_and_its_imports_are_read() {
    let facts = read("import pkg.two\n# a t-string\nhello = t\"Hello\"\n");

    assert_eq!(facts.header.parse, ParseStatus::Valid);
    assert_eq!(imports(&facts), [import(module("pkg.two"), 1, 1, vec![])]);
}

/// Only the branch under `TYPE_CHECKING` is for types only: its `elif` and its `else` are not, and neither is a branch before it.
///
/// Scenario: the members are four files, each of which first imports `TYPE_CHECKING` from `typing`, or `typing` itself where it writes the attribute. The first imports `two` under `if TYPE_CHECKING:` and `three` in its `else`. The second imports `two` under `if typing.TYPE_CHECKING:`, `three` under an `elif` on the version, and `four` in the `else`. The third imports `two` under an `if` on the version, `three` under `elif TYPE_CHECKING:`, and `four` in the `else`. The fourth, under `if TYPE_CHECKING:`, imports `two` and `three` in the two branches of an `if` on the version, `four` under a second `if TYPE_CHECKING:`, and `five` after it. What each file's imports after its first stand in is asked.
///
/// Expected behavior:
/// - in the first, `two` is under `TypeChecking` and `three` under an `if`;
/// - in the second, `two` is under `TypeChecking`, and `three` and `four` each under an `if`;
/// - in the third, `three` alone is under `TypeChecking`;
/// - in the fourth, each of the four imports has `TypeChecking` first among its guards.
#[test]
fn only_the_branch_under_type_checking_is_for_types_only() {
    let sources = [
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import two\nelse:\n    import three\n",
        "import typing\nif typing.TYPE_CHECKING:\n    import two\nelif sys.version_info >= (3, 12):\n    import three\nelse:\n    import four\n",
        "from typing import TYPE_CHECKING\nif sys.version_info >= (3, 12):\n    import two\nelif TYPE_CHECKING:\n    import three\nelse:\n    import four\n",
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    if sys.version_info >= (3, 12):\n        import two\n    else:\n        import three\n    if TYPE_CHECKING:\n        import four\n    import five\n",
    ];

    let [otherwise, both, middle, nested] = sources.map(|source| {
        let mut stood = stands(&read(source));
        stood.remove(0);
        stood
    });

    let within = |name: &str, within: Vec<Within>| (name.to_owned(), within);
    let checking = || guard(Guard::TypeChecking);
    let plain = || guard(Guard::If);
    assert_eq!(
        otherwise,
        [
            within("two", vec![checking()]),
            within("three", vec![plain()])
        ]
    );
    assert_eq!(
        both,
        [
            within("two", vec![checking()]),
            within("three", vec![plain()]),
            within("four", vec![plain()]),
        ]
    );
    assert_eq!(
        middle,
        [
            within("two", vec![plain()]),
            within("three", vec![checking()]),
            within("four", vec![plain()]),
        ]
    );
    assert_eq!(
        nested,
        [
            within("two", vec![checking(), plain()]),
            within("three", vec![checking(), plain()]),
            within("four", vec![checking(), checking()]),
            within("five", vec![checking()]),
        ]
    );
}
