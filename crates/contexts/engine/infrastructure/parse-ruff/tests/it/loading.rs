// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a reader of the facts needs to say when an import loads, form by
//! form: where each form of statement stands, whether it is lazy, and
//! whether its name is used while its module loads. `docs/spec/graph.md`,
//! statement 2.6, reads a hop word from exactly these, and each expected
//! value here is written from the text of the source by that statement's
//! own order. Which uses count is held in `uses.rs`.
//!
//! The text of one file does not decide, and so no test here holds: the
//! lazy mode of a run, and a filter set while the program runs; whether a
//! branch is taken or a fallback run; whether a function is called while
//! its module loads; the parent packages loaded on the way to `a.b.c`;
//! what a relative origin names; whether a `finally` runs after an
//! exception; and a module named by a string, as in
//! `importlib.import_module("shop.dyn")`, which is no import statement.

use std::slice::from_ref;

use facts::{Change, Clause, Extent, Guard, Import, Imported, Names, ParseStatus, Within};

use crate::given::{
    Stated, absolute, at, class, from, function, guard, import, imports, module, module_as, read,
    relative, tried,
};

/// Returns `import`, written `lazy`.
fn lazy(import: Stated) -> Stated {
    Stated {
        lazy: true,
        ..import
    }
}

/// Returns `import`, its name first used while its module loads at `line`
/// and `column`.
fn used(import: Stated, line: u32, column: u32) -> Stated {
    Stated {
        used_while_loading: Some(at(line, column)),
        ..import
    }
}

/// Returns the import of the module `name`, at `line` and `column`, in
/// `within`, not lazy, its name not used.
fn of(name: &str, line: u32, column: u32, within: Vec<Within>) -> Stated {
    import(module(name), line, column, within)
}

/// Returns the one guard of the clause `clause` of a `try` statement.
fn attempt(clause: Clause) -> Vec<Within> {
    vec![tried(clause)]
}

/// Each form of import that is not written `lazy` is read where it stands, with its first use.
///
/// Scenario: the members are thirteen files, one for each form of a plain run: an import at the top; in a function that is never called; under `if TYPE_CHECKING:` at the top, in a function, and in its `else`, each after `from typing import TYPE_CHECKING`; in a class body at the top; in a class body inside a function; beside a call of `importlib.import_module` with a string; in a `try` and in its `except`; under a test of the version; `import a.b.c`; in a function that the file calls at its top; and used in annotations alone, after `from __future__ import annotations`.
///
/// Expected behavior:
/// - each file's imports are exactly those listed beside it: what each names, the line and the column of its statement, the bodies and guards that it stands in from the outside in, not lazy, and where its name is first used while the module loads;
/// - the module that a string names in a call is no import: of that file, the facts hold `importlib` alone, used at line 2;
/// - `import a.b.c` is one import, of `a.b.c`;
/// - the name used in annotations alone has no use.
#[test]
fn each_form_of_import_that_is_not_lazy_is_read_where_it_stands() {
    let checking = || guard(Guard::TypeChecking);
    let plain = Clause::Try { finally: false };
    let handler = Clause::Except { finally: false };
    let future = import(from(absolute("__future__"), "annotations"), 1, 1, vec![]);
    let typing = || import(from(absolute("typing"), "TYPE_CHECKING"), 1, 1, vec![]);
    let members: [(&str, Vec<Stated>); 13] = [
        ("import shop.plain\n", vec![of("shop.plain", 1, 1, vec![])]),
        (
            "def f():\n    import shop.fn\n",
            vec![of("shop.fn", 2, 5, vec![function("f")])],
        ),
        (
            "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import shop.tc\n",
            vec![used(typing(), 2, 4), of("shop.tc", 3, 5, vec![checking()])],
        ),
        (
            "from typing import TYPE_CHECKING\ndef f():\n    if TYPE_CHECKING:\n        import shop.tc\n",
            vec![
                typing(),
                of("shop.tc", 4, 9, vec![function("f"), checking()]),
            ],
        ),
        (
            "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    pass\nelse:\n    import shop.rt\n",
            vec![
                used(typing(), 2, 4),
                of("shop.rt", 5, 5, vec![guard(Guard::If)]),
            ],
        ),
        (
            "class C:\n    import shop.cls\n",
            vec![of("shop.cls", 2, 5, vec![class("C")])],
        ),
        (
            "def f():\n    class Inner:\n        import shop.cls\n",
            vec![of("shop.cls", 3, 9, vec![function("f"), class("Inner")])],
        ),
        (
            "import importlib\nimportlib.import_module(\"shop.dyn\")\n",
            vec![used(of("importlib", 1, 1, vec![]), 2, 1)],
        ),
        (
            "try:\n    import shop.fast\nexcept ImportError:\n    import shop.slow\n",
            vec![
                of("shop.fast", 2, 5, attempt(plain)),
                of("shop.slow", 4, 5, attempt(handler)),
            ],
        ),
        (
            "import sys\nif sys.version_info >= (3, 99):\n    import shop.cond\n",
            vec![
                used(of("sys", 1, 1, vec![]), 2, 4),
                of("shop.cond", 3, 5, vec![guard(Guard::If)]),
            ],
        ),
        ("import a.b.c\n", vec![of("a.b.c", 1, 1, vec![])]),
        (
            "def load():\n    import shop.late\nload()\n",
            vec![of("shop.late", 2, 5, vec![function("load")])],
        ),
        (
            "from __future__ import annotations\nimport shop.ann\ndef f(x: shop.ann.T) -> shop.ann.T:\n    pass\n",
            vec![future, of("shop.ann", 2, 1, vec![])],
        ),
    ];

    for (source, expected) in &members {
        assert_eq!(&imports(&read(source)), expected, "{source:?}");
    }
}

/// A lazy import is read with its `lazy` and its first use, wherever the parser admits it.
///
/// Scenario: the members are six files: `lazy import x` whose name is used in a function alone; one whose name is used at the top; one that is never used; and three that Python refuses and the parser admits: a `lazy import` inside a `try`, one in a class body, and a lazy star import.
///
/// Expected behavior:
/// - each file's one import is lazy, at its statement's place;
/// - the name used in a function alone has no use while the module loads, and neither has the name that is never used; the name used at the top is used at line 2 column 1;
/// - the import inside a `try` stands in the `try` clause, the one in a class body in the class `C`, and the star is a star of `x`;
/// - the file with a `lazy import` inside a `try` is valid, as the parser reads it.
#[test]
fn a_lazy_import_is_read_with_its_lazy_and_its_first_use() {
    let in_try = "try:\n    lazy import x\nexcept ImportError:\n    pass\n";
    let star = Imported::Star {
        origin: absolute("x"),
    };
    let members: [(&str, Stated); 6] = [
        (
            "class C:\n    lazy import x\n",
            lazy(of("x", 2, 5, vec![class("C")])),
        ),
        ("lazy from x import *\n", lazy(import(star, 1, 1, vec![]))),
        (
            "lazy import x\ndef f():\n    return x.a\n",
            lazy(of("x", 1, 1, vec![])),
        ),
        (
            "lazy import x\nx.a\n",
            used(lazy(of("x", 1, 1, vec![])), 2, 1),
        ),
        ("lazy import x\n", lazy(of("x", 1, 1, vec![]))),
        (
            in_try,
            lazy(of("x", 2, 5, attempt(Clause::Try { finally: false }))),
        ),
    ];

    for (source, expected) in &members {
        assert_eq!(imports(&read(source)), from_ref(expected), "{source:?}");
    }
    assert_eq!(read(in_try).header.parse, ParseStatus::Valid);
}

/// Each position at the top and in a `try` statement that a run whose lazy mode is `all` reads apart is told apart by the facts.
///
/// Scenario: the members are ten files, one for each position of an import that is not written `lazy`: at the top, its name never used; at the top, its name used at the top; in the `try` clause of a `try` at the top; in an `except` clause; in the `else` of a `try` that has a `finally`; in the `else` of a `try` with none; in such an `else` inside another `try` clause, and inside an `except` clause; in a `finally`; and in a `try` nested in an `if` at the top.
///
/// Expected behavior:
/// - each file's one import is exactly the one listed beside it, none of them lazy;
/// - the two imports at the top differ in their first use alone: none, and line 2 column 1;
/// - an `else` says whether its statement has a `finally`, and an `else` inside another clause lists that clause first, so that the three readings of an `else` are told apart;
/// - a `finally` is named as such, and a `try` in an `if` lists the `if` first.
#[test]
fn each_position_in_a_try_that_the_mode_all_reads_apart_is_told_apart() {
    let plain = Clause::Try { finally: false };
    let handler = Clause::Except { finally: false };
    let otherwise = Clause::Else { finally: false };
    let members: [(&str, Stated); 10] = [
        ("import shop.a\n", of("shop.a", 1, 1, vec![])),
        (
            "import shop.a\nshop.a.f()\n",
            used(of("shop.a", 1, 1, vec![]), 2, 1),
        ),
        (
            "try:\n    import shop.a\nexcept E:\n    pass\n",
            of("shop.a", 2, 5, attempt(plain)),
        ),
        (
            "try:\n    pass\nexcept E:\n    import shop.a\n",
            of("shop.a", 4, 5, attempt(handler)),
        ),
        (
            "try:\n    pass\nexcept E:\n    pass\nelse:\n    import shop.a\nfinally:\n    pass\n",
            of("shop.a", 6, 5, attempt(Clause::Else { finally: true })),
        ),
        (
            "try:\n    pass\nexcept E:\n    pass\nelse:\n    import shop.a\n",
            of("shop.a", 6, 5, attempt(otherwise)),
        ),
        (
            "try:\n    try:\n        pass\n    except E:\n        pass\n    else:\n        import shop.a\nexcept E:\n    pass\n",
            of("shop.a", 7, 9, vec![tried(plain), tried(otherwise)]),
        ),
        (
            "try:\n    pass\nexcept E:\n    try:\n        pass\n    except E:\n        pass\n    else:\n        import shop.a\n",
            of("shop.a", 9, 9, vec![tried(handler), tried(otherwise)]),
        ),
        (
            "try:\n    pass\nfinally:\n    import shop.a\n",
            of("shop.a", 4, 5, attempt(Clause::Finally)),
        ),
        (
            "if x:\n    try:\n        import shop.a\n    except E:\n        pass\n",
            of("shop.a", 3, 9, vec![guard(Guard::If), tried(plain)]),
        ),
    ];

    for (source, expected) in &members {
        assert_eq!(imports(&read(source)), from_ref(expected), "{source:?}");
    }
}

/// A star import, a class body and each other block at the top are each named as written, so that what the mode `all` keeps eager is told from what it defers.
///
/// Scenario: the members are seven files with one import each, not written `lazy`: a star import at the top; an import in a class body; and an import under a `with`, an `if`, a `for`, a `while` and a `match` at the top.
///
/// Expected behavior:
/// - the star import is a star of its origin, `shop.e_star`, in nothing;
/// - the import in the class body stands in the class `C`;
/// - the five others each stand in one guard, of their own block: `with`, `if`, `for`, `while` and `match`.
#[test]
fn a_star_a_class_body_and_each_other_block_are_each_named_as_written() {
    let star = Imported::Star {
        origin: absolute("shop.e_star"),
    };
    let members: [(&str, Stated); 7] = [
        (
            "if x:\n    import shop.a\n",
            of("shop.a", 2, 5, vec![guard(Guard::If)]),
        ),
        ("from shop.e_star import *\n", import(star, 1, 1, vec![])),
        (
            "class C:\n    import shop.a\n",
            of("shop.a", 2, 5, vec![class("C")]),
        ),
        (
            "with x:\n    import shop.a\n",
            of("shop.a", 2, 5, vec![guard(Guard::With)]),
        ),
        (
            "for x in y:\n    import shop.a\n",
            of("shop.a", 2, 5, vec![guard(Guard::For)]),
        ),
        (
            "while x:\n    import shop.a\n",
            of("shop.a", 2, 5, vec![guard(Guard::While)]),
        ),
        (
            "match x:\n    case 1:\n        import shop.a\n",
            of("shop.a", 3, 9, vec![guard(Guard::Match)]),
        ),
    ];

    for (source, expected) in &members {
        assert_eq!(imports(&read(source)), from_ref(expected), "{source:?}");
    }
}

/// A file's `__lazy_modules__` and its imports are each read as written, with their places, so that a reader can match them.
///
/// Scenario: one file sets `__lazy_modules__` to `"tpkg.one"` and `"tpkg"` on line 1, and then writes `import tpkg.one`, `from tpkg import one`, `from . import two` and `import tpkg.three as alias`. A second imports `shop.a` on line 1 and sets the list to it on line 2. A third sets the list to `"x"`, removes `"x"` from it, imports `x`, deletes the list and imports `y`. A fourth writes `lazy import a.b` and then `a.b.c`.
///
/// Expected behavior:
/// - of the first, the list is set once, to both names, whole, at line 1; `import tpkg.one` names `tpkg.one` whole; `from tpkg import one` names `one` of the origin `tpkg`; the relative import keeps its one dot and no module; and the alias is apart from the module `tpkg.three`;
/// - of the second, the import stands at line 1 and the statement of the list at line 2, so the import is above it;
/// - of the third, the list is set at line 1, removed from at line 2 and deleted at line 4, and the imports stand at lines 3 and 5;
/// - of the fourth, the import binds `a`, which is used at line 2 column 1.
#[test]
fn a_file_s_lazy_modules_and_its_imports_are_each_read_as_written() {
    let listed = |line, change, names: &[&str]| Names {
        place: at(line, 1),
        guards: Vec::new(),
        change,
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        extent: Extent::Whole,
    };

    let matching = read(
        "__lazy_modules__ = [\"tpkg.one\", \"tpkg\"]\nimport tpkg.one\nfrom tpkg import one\nfrom . import two\nimport tpkg.three as alias\n",
    );
    let above = read("import shop.a\n__lazy_modules__ = [\"shop.a\"]\n");
    let changed = read(
        "__lazy_modules__ = [\"x\"]\n__lazy_modules__.remove(\"x\")\nimport x\ndel __lazy_modules__\nimport y\n",
    );
    let dotted = read("lazy import a.b\na.b.c\n");

    assert_eq!(
        matching.lazy_modules,
        [listed(1, Change::Sets, &["tpkg.one", "tpkg"])]
    );
    assert_eq!(
        imports(&matching),
        [
            import(module("tpkg.one"), 2, 1, vec![]),
            import(from(absolute("tpkg"), "one"), 3, 1, vec![]),
            import(from(relative(1, None), "two"), 4, 1, vec![]),
            import(module_as("tpkg.three", "alias"), 5, 1, vec![]),
        ]
    );
    assert_eq!(imports(&above), [import(module("shop.a"), 1, 1, vec![])]);
    assert_eq!(above.lazy_modules, [listed(2, Change::Sets, &["shop.a"])]);
    assert_eq!(
        changed.lazy_modules,
        [
            listed(1, Change::Sets, &["x"]),
            listed(2, Change::Removes, &["x"]),
            listed(4, Change::Deletes, &[]),
        ]
    );
    assert_eq!(
        imports(&changed),
        [
            import(module("x"), 3, 1, vec![]),
            import(module("y"), 5, 1, vec![])
        ]
    );
    assert_eq!(dotted.imports.first().and_then(Import::binds), Some("a"));
    assert_eq!(
        imports(&dotted),
        [used(lazy(import(module("a.b"), 1, 1, vec![])), 2, 1)]
    );
}

/// A name of `__lazy_modules__` is read in the position that its import stands in, one that Python keeps eager among them.
///
/// Scenario: the members are five files that each set `__lazy_modules__` to `"shop.a"` on line 1 and then import `shop.a`: at the top, its name never used; at the top, its name used on the line after; inside a `try`; in a class body; and as a star import.
///
/// Expected behavior:
/// - each file's list is set to `shop.a`, whole, at line 1;
/// - the first import, at the top, has no use; the second is used at line 3 column 1; the third stands in the `try` clause; the fourth in the class `C`; and the fifth is a star of `shop.a`.
#[test]
fn a_name_of_lazy_modules_is_read_in_the_position_that_its_import_stands_in() {
    let set = "__lazy_modules__ = [\"shop.a\"]\n";
    let members: [(&str, Stated); 5] = [
        ("import shop.a\n", import(module("shop.a"), 2, 1, vec![])),
        (
            "import shop.a\nshop.a.f()\n",
            used(import(module("shop.a"), 2, 1, vec![]), 3, 1),
        ),
        (
            "try:\n    import shop.a\nexcept E:\n    pass\n",
            import(
                module("shop.a"),
                3,
                5,
                vec![tried(Clause::Try { finally: false })],
            ),
        ),
        (
            "class C:\n    import shop.a\n",
            import(module("shop.a"), 3, 5, vec![class("C")]),
        ),
        (
            "from shop.a import *\n",
            import(
                Imported::Star {
                    origin: absolute("shop.a"),
                },
                2,
                1,
                vec![],
            ),
        ),
    ];

    for (rest, expected) in &members {
        let facts = read(&format!("{set}{rest}"));
        assert_eq!(
            facts.lazy_modules,
            [Names {
                place: at(1, 1),
                guards: Vec::new(),
                change: Change::Sets,
                names: vec!["shop.a".to_owned()],
                extent: Extent::Whole,
            }],
            "{rest:?}"
        );
        assert_eq!(imports(&facts), from_ref(expected), "{rest:?}");
    }
}
