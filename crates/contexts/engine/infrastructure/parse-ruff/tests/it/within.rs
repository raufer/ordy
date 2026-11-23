// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bodies and the guards that a statement stands in, from the outside
//! in. Each expected list is read off the source by Python's own block
//! structure: a body for each `class` and `def` around the statement, and a
//! guard for each branch, clause and loop.

use facts::{Clause, Guard, Within};

use crate::given::{class, function, guard, method, read, stands, tried};

/// Returns `name` with what an import of it stands in.
fn within(name: &str, within: Vec<Within>) -> (String, Vec<Within>) {
    (name.to_owned(), within)
}

/// An import stands in each body around it, from the outside in, and a `def` in a class is a method.
///
/// Scenario: a file imports `a` at its top; `b` in a class `C`; `c` in `C`'s `def m`; `d` in a `def inner` inside `m`; `e` in a class `Local` inside `m`; `f` in `Local`'s `def n`; `g` in a `def f` at the top; `h` in a class `K` inside `f`; and `i` in an `async def g`.
///
/// Expected behavior:
/// - `a` stands in nothing;
/// - `b` in the class `C`; `c` in `C` and the method `m`; `d` in `C`, `m` and the function `inner`, whose nearest body is no class; `e` in `C`, `m` and the class `Local`; `f` in `C`, `m`, `Local` and the method `n`;
/// - `g` in the function `f`; `h` in `f` and the class `K`; `i` in the function `g`.
#[test]
fn an_import_stands_in_each_body_around_it_from_the_outside_in() {
    let source = "import a\nclass C:\n    import b\n    def m(self):\n        import c\n        def inner():\n            import d\n        class Local:\n            import e\n            def n(self):\n                import f\ndef f():\n    import g\n    class K:\n        import h\nasync def g():\n    import i\n";

    let facts = read(source);

    assert_eq!(
        stands(&facts),
        [
            within("a", vec![]),
            within("b", vec![class("C")]),
            within("c", vec![class("C"), method("m")]),
            within("d", vec![class("C"), method("m"), function("inner")]),
            within("e", vec![class("C"), method("m"), class("Local")]),
            within(
                "f",
                vec![class("C"), method("m"), class("Local"), method("n")]
            ),
            within("g", vec![function("f")]),
            within("h", vec![function("f"), class("K")]),
            within("i", vec![function("g")]),
        ]
    );
}

/// A `def` whose nearest body is a class's is a method, with guards between them or without.
///
/// Scenario: a class `C` holds an `if`, whose branch holds a `def m`, whose body imports `a`; and a `def f` at the top holds an `if` whose branch holds a `def g` that imports `b`.
///
/// Expected behavior:
/// - `a` stands in the class `C`, an `if` and the method `m`;
/// - `b` stands in the function `f`, an `if` and the function `g`.
#[test]
fn a_def_whose_nearest_body_is_a_class_s_is_a_method_through_guards() {
    let source = "class C:\n    if x:\n        def m(self):\n            import a\ndef f():\n    if x:\n        def g():\n            import b\n";

    let facts = read(source);

    assert_eq!(
        stands(&facts),
        [
            within("a", vec![class("C"), guard(Guard::If), method("m")]),
            within("b", vec![function("f"), guard(Guard::If), function("g")]),
        ]
    );
}

/// Each block that guards a statement is named: `if`, `with`, `for`, `while` and `match`, a loop's `else` as its loop.
///
/// Scenario: a file imports `a`, `b` and `c` under an `if`, its `elif` and its `else`; `d` under a `with`; `e` and `f` in the body and the `else` of a `for`; `g` and `h` in the body and the `else` of a `while`; `i` and `j` in two `case` blocks of a `match`; and, in an `async def w`, `k` under an `async with` and `l` under an `async for`.
///
/// Expected behavior:
/// - `a`, `b` and `c` each stand in an `if`; `d` in a `with`; `e` and `f` in a `for`; `g` and `h` in a `while`; `i` and `j` in a `match`;
/// - `k` stands in the function `w` and a `with`, and `l` in `w` and a `for`.
#[test]
fn each_block_that_guards_a_statement_is_named() {
    let source = "if x:\n    import a\nelif y:\n    import b\nelse:\n    import c\nwith x:\n    import d\nfor x in y:\n    import e\nelse:\n    import f\nwhile x:\n    import g\nelse:\n    import h\nmatch x:\n    case 1:\n        import i\n    case _:\n        import j\nasync def w():\n    async with x:\n        import k\n    async for x in y:\n        import l\n";

    let facts = read(source);

    assert_eq!(
        stands(&facts),
        [
            within("a", vec![guard(Guard::If)]),
            within("b", vec![guard(Guard::If)]),
            within("c", vec![guard(Guard::If)]),
            within("d", vec![guard(Guard::With)]),
            within("e", vec![guard(Guard::For)]),
            within("f", vec![guard(Guard::For)]),
            within("g", vec![guard(Guard::While)]),
            within("h", vec![guard(Guard::While)]),
            within("i", vec![guard(Guard::Match)]),
            within("j", vec![guard(Guard::Match)]),
            within("k", vec![function("w"), guard(Guard::With)]),
            within("l", vec![function("w"), guard(Guard::For)]),
        ]
    );
}

/// Each clause of a `try` statement is named, with whether its statement has a `finally`.
///
/// Scenario: the members are four files. The first imports `a`, `b` and `c` in the `try`, the `except` and the `else` of a statement with no `finally`. The second imports `a`, `b`, `c` and `d` in the `try`, the `except`, the `else` and the `finally` of one statement. The third imports `a` and `b` in the `try` and the `except*` of a statement with no `finally`. The fourth imports `a` and `b` in the `try` and the `finally` of a statement with no handler.
///
/// Expected behavior:
/// - in the first, the clauses are `Try`, `Except` and `Else`, each of a statement with no `finally`;
/// - in the second, `Try`, `Except` and `Else`, each of a statement with a `finally`, and `Finally`;
/// - in the third, `Try` and `Except`, with no `finally`: `except*` is read as `except`;
/// - in the fourth, `Try` of a statement with a `finally`, and `Finally`.
#[test]
fn each_clause_of_a_try_is_named_with_whether_its_statement_has_a_finally() {
    let sources = [
        "try:\n    import a\nexcept E:\n    import b\nelse:\n    import c\n",
        "try:\n    import a\nexcept E:\n    import b\nelse:\n    import c\nfinally:\n    import d\n",
        "try:\n    import a\nexcept* E:\n    import b\n",
        "try:\n    import a\nfinally:\n    import b\n",
    ];

    let [plain, whole, starred, bare] = sources.map(|source| stands(&read(source)));

    assert_eq!(
        plain,
        [
            within("a", vec![tried(Clause::Try { finally: false })]),
            within("b", vec![tried(Clause::Except { finally: false })]),
            within("c", vec![tried(Clause::Else { finally: false })]),
        ]
    );
    assert_eq!(
        whole,
        [
            within("a", vec![tried(Clause::Try { finally: true })]),
            within("b", vec![tried(Clause::Except { finally: true })]),
            within("c", vec![tried(Clause::Else { finally: true })]),
            within("d", vec![tried(Clause::Finally)]),
        ]
    );
    assert_eq!(
        starred,
        [
            within("a", vec![tried(Clause::Try { finally: false })]),
            within("b", vec![tried(Clause::Except { finally: false })]),
        ]
    );
    assert_eq!(
        bare,
        [
            within("a", vec![tried(Clause::Try { finally: true })]),
            within("b", vec![tried(Clause::Finally)]),
        ]
    );
}

/// Guards are listed from the outside in, a clause inside another clause after it.
///
/// Scenario: a `try` with no `finally` holds, in its `try` clause, a second `try` with no `finally` that imports `a` in its own `try` clause and `b` in its `else`; then an `if` holds a `try` that imports `c`; then a `with` holds a `for` that holds a `while` that imports `d`.
///
/// Expected behavior:
/// - `a` stands in the outer `Try` and then the inner `Try`;
/// - `b` stands in the outer `Try` and then the inner `Else`, so a reader can tell that an outer clause holds that `else`;
/// - `c` stands in an `if` and then a `Try`;
/// - `d` stands in a `with`, a `for` and a `while`, in that order.
#[test]
fn guards_are_listed_from_the_outside_in() {
    let source = "try:\n    try:\n        import a\n    except E:\n        pass\n    else:\n        import b\nexcept E:\n    pass\nif x:\n    try:\n        import c\n    except E:\n        pass\nwith x:\n    for y in z:\n        while y:\n            import d\n";

    let facts = read(source);

    let outer = tried(Clause::Try { finally: false });
    assert_eq!(
        stands(&facts),
        [
            within("a", vec![outer.clone(), outer.clone()]),
            within(
                "b",
                vec![outer.clone(), tried(Clause::Else { finally: false })]
            ),
            within("c", vec![guard(Guard::If), outer]),
            within(
                "d",
                vec![guard(Guard::With), guard(Guard::For), guard(Guard::While)]
            ),
        ]
    );
}

/// The body of an `if` whose test is one of three spellings of `TYPE_CHECKING` is read for types only.
///
/// Scenario: a file imports a name under each of these tests, in this order: `if TYPE_CHECKING:`; `if typing.TYPE_CHECKING:`; `if t.TYPE_CHECKING:`; `if ANY_NAME.TYPE_CHECKING:`; `if (TYPE_CHECKING):`; `if a.b.TYPE_CHECKING:`; then, after `from typing import TYPE_CHECKING as TC` at the top, `if TC:`; then the `elif TYPE_CHECKING:` of an `if x:`; and last `if TYPE_CHECKING:` inside a function `f`.
///
/// Expected behavior:
/// - the import of `TYPE_CHECKING` itself stands in nothing;
/// - each of the eight imports at the top stands in one guard, `TypeChecking`;
/// - the import in the function stands in `f` and then `TypeChecking`.
#[test]
fn the_body_of_an_if_on_a_spelling_of_type_checking_is_for_types_only() {
    let source = "if TYPE_CHECKING:\n    import a\nif typing.TYPE_CHECKING:\n    import b\nif t.TYPE_CHECKING:\n    import c\nif ANY_NAME.TYPE_CHECKING:\n    import d\nif (TYPE_CHECKING):\n    import e\nif a.b.TYPE_CHECKING:\n    import f\nfrom typing import TYPE_CHECKING as TC\nif TC:\n    import g\nif x:\n    pass\nelif TYPE_CHECKING:\n    import h\ndef f():\n    if TYPE_CHECKING:\n        import i\n";

    let facts = read(source);

    let checking = || vec![guard(Guard::TypeChecking)];
    assert_eq!(
        stands(&facts),
        [
            within("a", checking()),
            within("b", checking()),
            within("c", checking()),
            within("d", checking()),
            within("e", checking()),
            within("f", checking()),
            within("TYPE_CHECKING", vec![]),
            within("g", checking()),
            within("h", checking()),
            within("i", vec![function("f"), guard(Guard::TypeChecking)]),
        ]
    );
}

/// No other test is read as `TYPE_CHECKING`, and neither is the `else` of one that is.
///
/// Scenario: a file imports a name under each of these, in this order: `if not TYPE_CHECKING:` and its `else`; the `else` of `if TYPE_CHECKING:`; `if TYPE_CHECKING is True:`; `if TYPE_CHECKING and x:`; `if TYPE_CHECKING or x:`; `if type_checking:`; `while TYPE_CHECKING:`; `if False:`; `if TC:` after `TC = TYPE_CHECKING`; `if LATER:` written before `from typing import TYPE_CHECKING as LATER`; and `if typing.TYPE_CHECKING():`.
///
/// Expected behavior:
/// - each import but the one under `while` stands in one guard, an `if`;
/// - the import under `while TYPE_CHECKING:` stands in a `while`;
/// - the import of `TYPE_CHECKING` as `LATER` stands in nothing.
#[test]
fn no_other_test_is_read_as_type_checking_nor_is_its_else() {
    let source = "if not TYPE_CHECKING:\n    import a\nelse:\n    import b\nif TYPE_CHECKING:\n    pass\nelse:\n    import c\nif TYPE_CHECKING is True:\n    import d\nif TYPE_CHECKING and x:\n    import e\nif TYPE_CHECKING or x:\n    import f\nif type_checking:\n    import g\nwhile TYPE_CHECKING:\n    import h\nif False:\n    import i\nTC = TYPE_CHECKING\nif TC:\n    import j\nif LATER:\n    import k\nfrom typing import TYPE_CHECKING as LATER\nif typing.TYPE_CHECKING():\n    import l\n";

    let facts = read(source);

    let plain = || vec![guard(Guard::If)];
    assert_eq!(
        stands(&facts),
        [
            within("a", plain()),
            within("b", plain()),
            within("c", plain()),
            within("d", plain()),
            within("e", plain()),
            within("f", plain()),
            within("g", plain()),
            within("h", vec![guard(Guard::While)]),
            within("i", plain()),
            within("j", plain()),
            within("k", plain()),
            within("TYPE_CHECKING", vec![]),
            within("l", plain()),
        ]
    );
}

/// Inside the body of `if TYPE_CHECKING:`, each inner branch keeps the outer guard before its own.
///
/// Scenario: the body of `if TYPE_CHECKING:` holds an `if` on the version that imports `a`, with an `else` that imports `b`; then a second `if TYPE_CHECKING:` that imports `c`; then an import of `d`.
///
/// Expected behavior:
/// - `a` and `b` each stand in `TypeChecking` and then an `if`;
/// - `c` stands in `TypeChecking` twice;
/// - `d` stands in `TypeChecking` once.
#[test]
fn inside_type_checking_each_inner_branch_keeps_the_outer_guard() {
    let source = "if TYPE_CHECKING:\n    if sys.version_info >= (3, 12):\n        import a\n    else:\n        import b\n    if TYPE_CHECKING:\n        import c\n    import d\n";

    let facts = read(source);

    let checking = guard(Guard::TypeChecking);
    assert_eq!(
        stands(&facts),
        [
            within("a", vec![checking.clone(), guard(Guard::If)]),
            within("b", vec![checking.clone(), guard(Guard::If)]),
            within("c", vec![checking.clone(), checking.clone()]),
            within("d", vec![checking]),
        ]
    );
}
