// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the name that an import binds is first used while its module
//! loads. What runs while a module loads is Python 3.15's own order of
//! evaluation: a statement at the top level or in a class body runs where
//! it stands, with a class's bases, a decorator, a default, a
//! comprehension, an f-string or a t-string and the first iterable of a
//! generator expression; an annotation, the value of a `type` alias, a type
//! parameter's bound and the body of a `def`, a `lambda` or a generator
//! expression run later, or never.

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
/// Scenario: the members are twenty-three files that each open with `import x` on line 1 and then use `x` once, in code that runs while the module loads: a statement at the top; a statement in a class body; a class's base; a class's keyword; a decorator of a `def` and of a class; a default of a `def`; a keyword-only default; a default of a `lambda`; the element of a list comprehension, of a set comprehension and the value of a dict comprehension; the first iterable of a list comprehension whose own variable is named `x` too; a field of an f-string and of a t-string; the first iterable of a generator expression; an augmented assignment to `x`; a statement under an `if` at the top; the test of a `while`; a value pattern of a `case`; the type of an `except`; the object of an attribute that is assigned; and the item of a `with`.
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
        ("import x\ny = [x for x in x.items]\n", at(2, 17)),
        ("import x\ny = f\"{x.a}\"\n", at(2, 8)),
        ("import x\ny = t\"{x.a}\"\n", at(2, 8)),
        ("import x\ny = (i for i in x.items)\n", at(2, 17)),
        ("import x\nx += 1\n", at(2, 1)),
        ("import x\nif c:\n    x.f()\n", at(3, 5)),
        ("import x\nwhile x.more():\n    pass\n", at(2, 7)),
        (
            "import x\nmatch v:\n    case x.A:\n        pass\n",
            at(3, 10),
        ),
        (
            "import x\ntry:\n    pass\nexcept x.E:\n    pass\n",
            at(4, 8),
        ),
        ("import x\nx.a = 1\n", at(2, 1)),
        ("import x\nwith x.open() as f:\n    pass\n", at(2, 6)),
    ];

    for (source, place) in members {
        assert_eq!(uses_of_x(source), [Some(place)], "{source:?}");
    }
}

/// What does not run while the module loads, and what does not read the name, is no use.
///
/// Scenario: the members are twenty-four files that each import `x` and then write `x` once where it is not used while the module loads: the annotation of a variable; the annotation of a parameter and of a return; the same variable's annotation after `from __future__ import annotations`; the value of a `type` alias; a type parameter's bound, of a `def` and of a class; the body of a `lambda`; the element, a condition and a second iterable of a generator expression; a `del`; an assignment to the name; the target of a `for`; the name after `as` of a `with`; a second import of the name; a string in `__all__`; a string in `globals()[...]`; the body of a function; a use on the line before the import; and the name that a comprehension binds for itself, in its element: a list's, bound plainly and bound inside a nested target, a set's and a dict's.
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
        "import x\ny = (x.f(i) for i in z)\n",
        "import x\ny = (i for i in z if x.ok(i))\n",
        "import x\ny = (j for i in z for j in x.items)\n",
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

/// An import in a function has no use while its module loads, and one in a class body has the uses that run with the class.
///
/// Scenario: the members are four files: a function whose body imports `x`, with a use of `x` at the top after it; a method whose body imports `x`, with a use in its class's body after it; a class whose body imports `x` and then uses it in an assignment; and a function whose body holds a class whose body imports `x` and uses it.
///
/// Expected behavior:
/// - the import in the function has no use, and neither has the one in the method;
/// - the import in the class body is used at line 3 column 9;
/// - the import in the class inside the function has no use, since no body of that function runs while the module loads.
#[test]
fn an_import_in_a_function_has_no_use_while_its_module_loads() {
    let sources = [
        "def f():\n    import x\nx.a\n",
        "class C:\n    def m(self):\n        import x\n    y = x.a\n",
        "class C:\n    import x\n    y = x.a\n",
        "def f():\n    class C:\n        import x\n        y = x.a\n",
    ];

    let found = sources.map(|source| used(&read(source)));

    assert_eq!(found[0], [None]);
    assert_eq!(found[1], [None]);
    assert_eq!(found[2], [Some(at(3, 9))]);
    assert_eq!(found[3], [None]);
}
