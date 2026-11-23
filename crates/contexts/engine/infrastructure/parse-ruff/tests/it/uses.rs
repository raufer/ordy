// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the name that an import binds is first used while its module
//! loads. What runs while a module loads is Python 3.15's own order of
//! evaluation: a statement at the top level or in a class body runs where
//! it stands, with a class's bases, a decorator, a default, a comprehension
//! and an f-string or a t-string; an annotation, the value of a `type`
//! alias, a type parameter's bound, the body of a `def` or of a `lambda`
//! and the body of an `if TYPE_CHECKING:` run later, or never. Where the
//! text does not decide, the reading is wide: a generator expression counts
//! whole, and so does a use anywhere in the body of a loop that holds the
//! statement.

use facts::Place;

use crate::given::{at, read, used};

/// Returns, for each import of `source` that binds `x`, in the order
/// written, where the name is first used while its module loads.
fn uses_of_x(source: &str) -> Vec<Option<Place>> {
    read(source)
        .imports
        .iter()
        .filter(|import| import.binds() == Some("x"))
        .map(|import| import.used_while_loading)
        .collect()
}

/// Each use that runs while the module loads is the place where the name is written.
///
/// Scenario: the members are forty-one files that each open with `import x` on line 1 and then use `x` once, in code that runs while the module loads: a statement at the top; a statement in a class body; a class's base; a class's keyword; a decorator of a `def` and of a class; a default of a `def`; a keyword-only default; a default of a `lambda`; the element of a list comprehension, of a set comprehension and the value of a dict comprehension; a later iterable and a condition of a list comprehension; the first iterable of a list comprehension whose own variable is named `x` too; a field of an f-string, the format of a field, and a field of a t-string; the first iterable, the element, a condition and a later iterable of a generator expression; an augmented assignment to `x`, and one to an attribute of `x`; a statement under an `if` at the top; the test of an `if`, of an `elif` and of a `while`; the target and the iterable of a `for`; the item and the target of a `with`; the cause of a `raise`; the subject of a `match`, a value pattern and the guard of a `case`; the type of an `except`; the object of an attribute that is assigned and of one that is deleted; the message of an `assert`; and a statement after a comprehension that binds `x` for itself, whose names end with it.
///
/// Expected behavior:
/// - each file's import is used at the line and the column where that `x` is written, as listed beside the file.
#[test]
fn each_use_that_runs_while_the_module_loads_is_the_place_of_the_name() {
    let members = [
        ("import x\nx.f()\n", at(2, 1)),
        ("import x\nclass C:\n    y = x.f()\n", at(3, 9)),
        ("import x\nclass C(x.Base):\n    pass\n", at(2, 9)),
        ("import x\nclass C(metaclass=x.M):\n    pass\n", at(2, 19)),
        ("import x\n@x.d\ndef f():\n    pass\n", at(2, 2)),
        ("import x\n@x.d\nclass C:\n    pass\n", at(2, 2)),
        ("import x\ndef f(a=x.A):\n    pass\n", at(2, 9)),
        ("import x\ndef f(*, a=x.A):\n    pass\n", at(2, 12)),
        ("import x\nf = lambda a=x.A: a\n", at(2, 14)),
        ("import x\ny = [x.f(i) for i in z]\n", at(2, 6)),
        ("import x\ny = {x.f(i) for i in z}\n", at(2, 6)),
        ("import x\ny = {i: x.f(i) for i in z}\n", at(2, 9)),
        ("import x\ny = [j for i in z for j in x.items]\n", at(2, 28)),
        ("import x\ny = [i for i in z if x.ok(i)]\n", at(2, 22)),
        ("import x\ny = [x for x in x.items]\n", at(2, 17)),
        ("import x\ny = f\"{x.a}\"\n", at(2, 8)),
        ("import x\ny = f\"{z:{x.w}}\"\n", at(2, 11)),
        ("import x\ny = t\"{x.a}\"\n", at(2, 8)),
        ("import x\ny = (i for i in x.items)\n", at(2, 17)),
        ("import x\ny = (x.f(i) for i in z)\n", at(2, 6)),
        ("import x\ny = (i for i in z if x.ok(i))\n", at(2, 22)),
        ("import x\ny = (j for i in z for j in x.items)\n", at(2, 28)),
        ("import x\nx += 1\n", at(2, 1)),
        ("import x\nx.count += 1\n", at(2, 1)),
        ("import x\nif c:\n    x.f()\n", at(3, 5)),
        ("import x\nif x.ok:\n    pass\n", at(2, 4)),
        (
            "import x\nif c:\n    pass\nelif x.ok:\n    pass\n",
            at(4, 6),
        ),
        ("import x\nwhile x.more():\n    pass\n", at(2, 7)),
        ("import x\nfor x.item in z:\n    pass\n", at(2, 5)),
        ("import x\nfor i in x.items:\n    pass\n", at(2, 10)),
        ("import x\nwith x.open() as f:\n    pass\n", at(2, 6)),
        ("import x\nwith z as x.attr:\n    pass\n", at(2, 11)),
        ("import x\nraise E from x.cause\n", at(2, 14)),
        (
            "import x\nmatch x.v:\n    case 1:\n        pass\n",
            at(2, 7),
        ),
        (
            "import x\nmatch v:\n    case x.A:\n        pass\n",
            at(3, 10),
        ),
        (
            "import x\nmatch v:\n    case 1 if x.ok:\n        pass\n",
            at(3, 15),
        ),
        (
            "import x\ntry:\n    pass\nexcept x.E:\n    pass\n",
            at(4, 8),
        ),
        ("import x\nx.a = 1\n", at(2, 1)),
    ];
    let more = [
        ("import x\ndel x.attr\n", at(2, 5)),
        ("import x\nassert c, x.message\n", at(2, 11)),
        ("import x\ny = [x for x in z]\nx.a\n", at(3, 1)),
    ];

    for (source, place) in members.into_iter().chain(more) {
        assert_eq!(uses_of_x(source), [Some(place)], "{source:?}");
    }
}

/// Each kind of expression is read through to the name that it uses.
///
/// Scenario: the members are thirty-five files that each open with `import x` on line 1 and then use `x` once, in a part of an expression that no other test of this file reads: the second operand of `or` and of `+`; the operand of `-`; the test and the `else` of a conditional expression; a key, a value and an unpacked mapping of a dict; the second element of a set, of a list and of a tuple; what `await`, `yield` and `yield from` take; the last operand of a comparison; a positional and a keyword argument of a call; the object and the index of an item; a starred element; the lower bound, the upper bound and the step of a slice; the value of `:=`; the value of an annotated assignment; what `return` and `raise` take; and, in a `case`, an element of a sequence, a key and a value of a mapping, the class of a class pattern, its positional and its keyword pattern, a pattern before `as`, and an alternative after `|`.
///
/// Expected behavior:
/// - each file's import is used at the line and the column where that `x` is written, as listed beside the file.
#[test]
fn each_kind_of_expression_is_read_through_to_the_name_that_it_uses() {
    let members = [
        ("import x\ny = a or x.b\n", at(2, 10)),
        ("import x\ny = a + x.b\n", at(2, 9)),
        ("import x\ny = -x.a\n", at(2, 6)),
        ("import x\ny = a if x.t else b\n", at(2, 10)),
        ("import x\ny = a if b else x.c\n", at(2, 17)),
        ("import x\ny = {x.k: 1}\n", at(2, 6)),
        ("import x\ny = {1: x.v}\n", at(2, 9)),
        ("import x\ny = {**x.d}\n", at(2, 8)),
        ("import x\ny = {a, x.b}\n", at(2, 9)),
        ("import x\ny = [a, x.b]\n", at(2, 9)),
        ("import x\ny = (a, x.b)\n", at(2, 9)),
        ("import x\ny = await x.a\n", at(2, 11)),
        ("import x\ny = yield x.a\n", at(2, 11)),
        ("import x\ny = yield from x.a\n", at(2, 16)),
        ("import x\ny = a < b < x.c\n", at(2, 13)),
        ("import x\nf(a, x.b)\n", at(2, 6)),
        ("import x\nf(a, k=x.b)\n", at(2, 8)),
        ("import x\ny = x.a[0]\n", at(2, 5)),
        ("import x\ny = a[x.i]\n", at(2, 7)),
        ("import x\ny = [*x.a]\n", at(2, 7)),
        ("import x\ny = a[x.lo:]\n", at(2, 7)),
        ("import x\ny = a[:x.hi]\n", at(2, 8)),
        ("import x\ny = a[::x.st]\n", at(2, 9)),
        ("import x\n(y := x.a)\n", at(2, 7)),
        ("import x\ny: int = x.a\n", at(2, 10)),
        ("import x\nreturn x.a\n", at(2, 8)),
        ("import x\nraise x.E\n", at(2, 7)),
        (
            "import x\nmatch v:\n    case [1, x.A]:\n        pass\n",
            at(3, 14),
        ),
        (
            "import x\nmatch v:\n    case {x.K: 1}:\n        pass\n",
            at(3, 11),
        ),
        (
            "import x\nmatch v:\n    case {1: x.A}:\n        pass\n",
            at(3, 14),
        ),
        (
            "import x\nmatch v:\n    case x.C():\n        pass\n",
            at(3, 10),
        ),
        (
            "import x\nmatch v:\n    case C(x.A):\n        pass\n",
            at(3, 12),
        ),
        (
            "import x\nmatch v:\n    case C(k=x.A):\n        pass\n",
            at(3, 14),
        ),
        (
            "import x\nmatch v:\n    case x.A as y:\n        pass\n",
            at(3, 10),
        ),
        (
            "import x\nmatch v:\n    case 1 | x.A:\n        pass\n",
            at(3, 14),
        ),
    ];

    for (source, place) in members {
        assert_eq!(uses_of_x(source), [Some(place)], "{source:?}");
    }
}

/// The parts of an expression are read in the order written, so that the first use met is the first written.
///
/// Scenario: the members are nineteen files that each open with `import x` on line 1 and then use `x` twice or more in one statement: in both operands of `or` and of `+`; in the three parts of a conditional expression, whose first written is the value before `if`; in a key and its value; in two elements of a list; in both operands of a comparison; in a call's function and its argument; in a positional and a keyword argument; in a keyword argument written before a starred one; in an item's object and its index; in both bounds of a slice; in two fields of an f-string; in a field and its format; in a comprehension's element and its condition; in a class pattern's class and its pattern; in a mapping pattern's key and its value; in two items of a `with`; in the test and the message of an `assert`; and in what a `raise` raises and its cause.
///
/// Expected behavior:
/// - each file's import is used at the first `x` that the statement writes, at the line and the column listed beside the file.
#[test]
fn the_parts_of_an_expression_are_read_in_the_order_written() {
    let members = [
        ("import x\ny = x.a or x.b\n", at(2, 5)),
        ("import x\ny = x.a + x.b\n", at(2, 5)),
        ("import x\ny = x.a if x.t else x.c\n", at(2, 5)),
        ("import x\ny = {x.k: x.v}\n", at(2, 6)),
        ("import x\ny = [x.a, x.b]\n", at(2, 6)),
        ("import x\ny = x.a < x.b\n", at(2, 5)),
        ("import x\nx.f(x.a)\n", at(2, 1)),
        ("import x\nf(x.a, k=x.b)\n", at(2, 3)),
        ("import x\nf(k=x.a, *x.b)\n", at(2, 5)),
        ("import x\ny = x.a[x.i]\n", at(2, 5)),
        ("import x\ny = a[x.lo:x.hi]\n", at(2, 7)),
        ("import x\ny = f\"{x.a}{x.b}\"\n", at(2, 8)),
        ("import x\ny = f\"{x.a:{x.w}}\"\n", at(2, 8)),
        ("import x\ny = [x.a for i in z if x.c]\n", at(2, 6)),
        (
            "import x\nmatch v:\n    case x.C(x.A):\n        pass\n",
            at(3, 10),
        ),
        (
            "import x\nmatch v:\n    case {x.K: x.A}:\n        pass\n",
            at(3, 11),
        ),
        ("import x\nwith x.a as f, x.b as g:\n    pass\n", at(2, 6)),
        ("import x\nassert x.t, x.m\n", at(2, 8)),
        ("import x\nraise x.E from x.c\n", at(2, 7)),
    ];

    for (source, place) in members {
        assert_eq!(uses_of_x(source), [Some(place)], "{source:?}");
    }
}

/// What does not run while the module loads, and what does not read the name, is no use.
///
/// Scenario: the members are twenty-six files that each import `x` and then write `x` once where it is not used while the module loads: the annotation of a variable; the annotation of a parameter and of a return; the same variable's annotation after `from __future__ import annotations`; the value of a `type` alias; a type parameter's bound, of a `def` and of a class; the body of a `lambda`; a `del`; an assignment to the name; the target of a `for`; the name after `as` of a `with`; a second import of the name; a string in `__all__`; a string in `globals()[...]`; the body of a function; a use on the line before the import; the name that a comprehension binds for itself, in its element: a list's, bound plainly and bound inside a nested target, a set's, a dict's and a generator expression's; that name in the comprehension's condition, and in a later iterable; the body of an `if TYPE_CHECKING:`, after the import of that name from `typing`; and the iterable of a `for` whose body holds the import, which runs once, before it.
///
/// Expected behavior:
/// - in each file, the first import of `x` has no use while its module loads.
#[test]
fn what_does_not_run_while_the_module_loads_is_no_use() {
    let members = [
        "import x\ny: x.T = 1\n",
        "import x\ndef f(a: x.T):\n    pass\n",
        "import x\ndef f() -> x.T:\n    pass\n",
        "from __future__ import annotations\nimport x\ny: x.T = 1\n",
        "import x\ntype A = x.T\n",
        "import x\ndef f[T: x.B]():\n    pass\n",
        "import x\nclass C[T: x.B]:\n    pass\n",
        "import x\nf = lambda: x.a\n",
        "import x\ndel x\n",
        "import x\nx = 1\n",
        "import x\nfor x in z:\n    pass\n",
        "import x\nwith z as x:\n    pass\n",
        "import x\nimport x\n",
        "import x\n__all__ = [\"x\"]\n",
        "import x\ny = globals()[\"x\"]\n",
        "import x\ndef f():\n    x.f()\n",
        "x.f()\nimport x\n",
        "import x\ny = [x for x in z]\n",
        "import x\ny = [x.a for a, (x, *b) in z]\n",
        "import x\ny = {x for x in z}\n",
        "import x\ny = {x: 1 for x in z}\n",
        "import x\ny = (x for x in z)\n",
        "import x\ny = [1 for x in z if x]\n",
        "import x\ny = [j for x in z for j in x]\n",
        "import x\nfrom typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    y = x.T\n",
        "for i in x.items:\n    import x\n",
    ];

    for source in members {
        assert_eq!(uses_of_x(source).first(), Some(&None), "{source:?}");
    }
}

/// The first use is the first written after the statement, for each import of the name, and the name is the one that the import binds.
///
/// Scenario: the members are nine files. Two imports of `x` with a use after each. Two imports of `x` and one use after both. A use in a comprehension's first iterable that is written after a use in its element. `import a.b` and a use of `a.b.c`. `import a.b as c`, then `a.b` and then `c`. `from a import b as c`, then `b` and then `c`. `from a import *` and a use of `a`. An import of `x` under an `if` at the top, used after it. And an import of `x`, an assignment to `x`, and then a use of `x`.
///
/// Expected behavior:
/// - of the two imports with a use each, the first has the use on line 2 and the second the use on line 4;
/// - the two imports with one use both have it, on line 3;
/// - the comprehension's use is the one in its element, column 6, though its iterable runs first;
/// - `import a.b` binds `a`, used at line 2 column 1;
/// - `import a.b as c` binds `c` alone, used on line 3;
/// - `from a import b as c` binds `c` alone, used on line 3;
/// - a star import binds no name that the file writes, and has no use;
/// - the import under an `if` has the use on line 3;
/// - the use written after the assignment still counts, at line 3: what the name refers to there is not followed.
#[test]
fn the_first_use_is_the_first_written_after_each_import_of_the_bound_name() {
    let sources = [
        "import x\nx.a\nimport x\nx.b\n",
        "import x\nimport x\nx.a\n",
        "import x\ny = [x.a for i in x.b]\n",
        "import a.b\na.b.c()\n",
        "import a.b as c\na.b\nc.d\n",
        "from a import b as c\nb.d\nc.d\n",
        "from a import *\na.b\n",
        "if c:\n    import x\nx.a\n",
        "import x\nx = 1\nx.a\n",
    ];

    let found = sources.map(|source| used(&read(source)));

    assert_eq!(found[0], [Some(at(2, 1)), Some(at(4, 1))]);
    assert_eq!(found[1], [Some(at(3, 1)), Some(at(3, 1))]);
    assert_eq!(found[2], [Some(at(2, 6))]);
    assert_eq!(found[3], [Some(at(2, 1))]);
    assert_eq!(found[4], [Some(at(3, 1))]);
    assert_eq!(found[5], [Some(at(3, 1))]);
    assert_eq!(found[6], [None]);
    assert_eq!(found[7], [Some(at(3, 1))]);
    assert_eq!(found[8], [Some(at(3, 1))]);
}

/// An import in a function or under `TYPE_CHECKING` has no use while its module loads, and one in a class body has the uses that run with the class.
///
/// Scenario: the members are five files: a function whose body imports `x`, with a use of `x` at the top after it; a method whose body imports `x`, with a use in its class's body after it; a class whose body imports `x` and then uses it in an assignment; a function whose body holds a class whose body imports `x` and uses it; and an import of `x` in the body of an `if TYPE_CHECKING:`, after the import of that name from `typing`, with a use of `x` at the top after it.
///
/// Expected behavior:
/// - the import in the function has no use, and neither has the one in the method;
/// - the import in the class body is used at line 3 column 9;
/// - the import in the class inside the function has no use, since no body of that function runs while the module loads;
/// - the import under `TYPE_CHECKING` has no use, since its statement does not run; the import of `TYPE_CHECKING` before it is used at line 2 column 4, by the test.
#[test]
fn an_import_in_a_function_has_no_use_while_its_module_loads() {
    let sources = [
        "def f():\n    import x\nx.a\n",
        "class C:\n    def m(self):\n        import x\n    y = x.a\n",
        "class C:\n    import x\n    y = x.a\n",
        "def f():\n    class C:\n        import x\n        y = x.a\n",
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import x\nx.a\n",
    ];

    let found = sources.map(|source| used(&read(source)));

    assert_eq!(found[0], [None]);
    assert_eq!(found[1], [None]);
    assert_eq!(found[2], [Some(at(3, 9))]);
    assert_eq!(found[3], [None]);
    assert_eq!(found[4], [Some(at(2, 4)), None]);
}

/// A use anywhere in the body of a loop that holds the statement counts, written before the statement too.
///
/// Scenario: the members are eight files whose import of `x` stands in a loop, or after one: a `for` whose body uses `x` on the line before the import; a `while` whose body does; a `while` whose test uses `x`, which runs again with the body; a `for` in a `for`, with the use in the outer body before the inner loop; a `for` whose body uses `x` both before and after the import; a `for` whose body holds a function that uses `x` before the import, and nothing else; a `for` in a function, with the use before the import; and a `for` at the top whose body uses `x` and whose `else` holds the import.
///
/// Expected behavior:
/// - the first five imports are used at the first use written in the loop: line 2 column 5, line 2 column 5, line 1 column 7, line 2 column 5, and line 2 column 5;
/// - the use in the body of a function does not run with the loop, so the sixth import has no use;
/// - no body of a function runs while the module loads, so the seventh has none;
/// - the `else` of a loop runs once, after it, so the eighth has none.
#[test]
fn a_use_anywhere_in_the_body_of_a_loop_that_holds_the_statement_counts() {
    let sources = [
        "for i in z:\n    x.a\n    import x\n",
        "while c:\n    x.a\n    import x\n",
        "while x.more():\n    import x\n",
        "for i in z:\n    x.a\n    for j in w:\n        import x\n",
        "for i in z:\n    x.a\n    import x\n    x.b\n",
        "for i in z:\n    def f():\n        x.a\n    import x\n",
        "def f():\n    for i in z:\n        x.a\n        import x\n",
        "for i in z:\n    x.a\nelse:\n    import x\n",
    ];

    let found = sources.map(|source| used(&read(source)));

    assert_eq!(found[0], [Some(at(2, 5))]);
    assert_eq!(found[1], [Some(at(2, 5))]);
    assert_eq!(found[2], [Some(at(1, 7))]);
    assert_eq!(found[3], [Some(at(2, 5))]);
    assert_eq!(found[4], [Some(at(2, 5))]);
    assert_eq!(found[5], [None]);
    assert_eq!(found[6], [None]);
    assert_eq!(found[7], [None]);
}
