// SPDX-License-Identifier: MIT OR Apache-2.0
//! An import statement, read in the form that it is written in. Each
//! expected import is the one that Python's grammar gives the statement:
//! its names, its dots, its alias, and the line and the column at which
//! the statement starts.

use facts::{Imported, ParseStatus};

use crate::given::{
    absolute, at, from, from_as, import, imports, module, module_as, read, relative,
};

/// Each form of import statement is read as one import for each name, in its statement's form.
///
/// Scenario: a file of twelve statements at its top level, each on a line of its own from line 1: `import a`, `import a.b.c`, `import a.b as c`, `import a, b as c`, `from a import b`, `from a.b import c as d`, `from a import b, c as d`, `from . import a`, `from .a import b`, `from ...a.b import c`, `from a import *` and `from .. import *`.
///
/// Expected behavior:
/// - the file is valid, and defines nothing;
/// - its imports are exactly the fourteen below, in the order written: a module with its alias for `import`, two for a statement of two names; a name of its origin with its alias for `from`, the origin from the top or by its count of dots with what follows them; and a star with its origin; each at column 1 of its statement's line, in no body and no guard, not lazy, its name not used.
#[test]
fn each_form_of_import_statement_is_read_in_its_form() {
    let source = "import a\nimport a.b.c\nimport a.b as c\nimport a, b as c\nfrom a import b\nfrom a.b import c as d\nfrom a import b, c as d\nfrom . import a\nfrom .a import b\nfrom ...a.b import c\nfrom a import *\nfrom .. import *\n";

    let facts = read(source);

    assert_eq!(
        (&facts.header.parse, &facts.definitions),
        (&ParseStatus::Valid, &vec![])
    );
    assert_eq!(
        imports(&facts),
        [
            import(module("a"), 1, 1, vec![]),
            import(module("a.b.c"), 2, 1, vec![]),
            import(module_as("a.b", "c"), 3, 1, vec![]),
            import(module("a"), 4, 1, vec![]),
            import(module_as("b", "c"), 4, 1, vec![]),
            import(from(absolute("a"), "b"), 5, 1, vec![]),
            import(from_as(absolute("a.b"), "c", "d"), 6, 1, vec![]),
            import(from(absolute("a"), "b"), 7, 1, vec![]),
            import(from_as(absolute("a"), "c", "d"), 7, 1, vec![]),
            import(from(relative(1, None), "a"), 8, 1, vec![]),
            import(from(relative(1, Some("a")), "b"), 9, 1, vec![]),
            import(from(relative(3, Some("a.b")), "c"), 10, 1, vec![]),
            import(
                Imported::Star {
                    origin: absolute("a")
                },
                11,
                1,
                vec![]
            ),
            import(
                Imported::Star {
                    origin: relative(2, None)
                },
                12,
                1,
                vec![]
            ),
        ]
    );
}

/// An import's place is where its statement starts, its column counted in characters.
///
/// Scenario: the members are six files with one import each: indented by four spaces in a function, on line 2; after `é = 1; ` on one line, where `é` is one character of two bytes; after the byte order mark of UTF-8, which is no character of the line; indented by one tab under an `if`; on the second line of a file whose lines end in `\r\n`; and on the second line of one whose lines end in a bare `\r`.
///
/// Expected behavior:
/// - the places are line 2 column 5; line 1 column 8; line 1 column 1; line 2 column 2; line 2 column 1; and line 2 column 1.
#[test]
fn an_import_s_place_is_where_its_statement_starts_in_characters() {
    let sources = [
        "def f():\n    import a\n",
        "é = 1; import a\n",
        "\u{feff}import a\n",
        "if x:\n\timport a\n",
        "x = 1\r\nimport a\r\n",
        "x = 1\rimport a\r",
    ];

    let places = sources.map(|source| read(source).imports.first().map(|import| import.place));

    assert_eq!(
        places,
        [
            Some(at(2, 5)),
            Some(at(1, 8)),
            Some(at(1, 1)),
            Some(at(2, 2)),
            Some(at(2, 1)),
            Some(at(2, 1))
        ]
    );
}

/// A statement written with `lazy` gives lazy imports, placed at `lazy`.
///
/// Scenario: a file of four statements: `lazy import a, b`, `lazy from c import d`, `import e` and `from f import g`.
///
/// Expected behavior:
/// - the five imports are lazy, lazy, lazy, not lazy and not lazy;
/// - each stands at column 1 of its line, where `lazy`, `import` or `from` is written.
#[test]
fn a_statement_written_with_lazy_gives_lazy_imports_placed_at_lazy() {
    let facts = read("lazy import a, b\nlazy from c import d\nimport e\nfrom f import g\n");

    let lazy: Vec<bool> = facts.imports.iter().map(|import| import.lazy).collect();
    let places: Vec<_> = facts.imports.iter().map(|import| import.place).collect();

    assert_eq!(lazy, [true, true, true, false, false]);
    assert_eq!(places, [at(1, 1), at(1, 1), at(2, 1), at(3, 1), at(4, 1)]);
}

/// A statement over several lines is placed where it starts, and a dotted name written with spaces is one name.
///
/// Scenario: a file whose first statement is `from a import (`, then `b,` and `c as d,` each on a line, then `)`; whose second, on line 5, is `import e . f`; and whose third, on lines 6 and 7, is `import g \` and `    , h`.
///
/// Expected behavior:
/// - the imports are `b` and `c` as `d` of `a`, both at line 1 column 1; the module `e.f` at line 5 column 1; and the modules `g` and `h`, both at line 6 column 1.
#[test]
fn a_statement_over_several_lines_is_placed_where_it_starts() {
    let facts =
        read("from a import (\n    b,\n    c as d,\n)\nimport e . f\nimport g \\\n    , h\n");

    assert_eq!(
        imports(&facts),
        [
            import(from(absolute("a"), "b"), 1, 1, vec![]),
            import(from_as(absolute("a"), "c", "d"), 1, 1, vec![]),
            import(module("e.f"), 5, 1, vec![]),
            import(module("g"), 6, 1, vec![]),
            import(module("h"), 6, 1, vec![]),
        ]
    );
}

/// A statement whose later keyword stands on a later line is placed at its first word.
///
/// Scenario: the members are four files of one import statement each, in which a backslash carries the statement onto a second line before a later keyword of it: `from shop.cart \` and then `import totals`, on lines 2 and 3, after an assignment; `lazy \` and then `import yaml`, on lines 1 and 2; `lazy from shop \` and then `import prices as p`, on lines 2 and 3, after a comment; and `from \` and then `shop import prices`, on lines 1 and 2. Python's `ast` gives each statement the line and the column of its first word.
///
/// Expected behavior:
/// - each file is read as one import;
/// - the places are line 2 column 1, line 1 column 1, line 2 column 1 and line 1 column 1: where `from`, `lazy`, `lazy` and `from` are written, and never the line of `import`;
/// - the second and the third are lazy, and the first and the fourth are not.
#[test]
fn a_statement_whose_later_keyword_stands_on_a_later_line_is_placed_at_its_first_word() {
    let sources = [
        "total = 0\nfrom shop.cart \\\n    import totals\n",
        "lazy \\\n    import yaml\n",
        "# the prices\nlazy from shop \\\n    import prices as p\n",
        "from \\\n    shop import prices\n",
    ];

    let found = sources.map(|source| {
        let imports = read(source).imports;
        let first = imports.first().map(|import| (import.place, import.lazy));
        (imports.len(), first)
    });

    assert_eq!(
        found,
        [
            (1, Some((at(2, 1), false))),
            (1, Some((at(1, 1), true))),
            (1, Some((at(2, 1), true))),
            (1, Some((at(1, 1), false))),
        ]
    );
}

/// A name is given as Python reads it: whole where it is not ASCII, and in the form that Python normalises it to.
///
/// Scenario: a file of four statements whose names are not ASCII: `from ñandú_模块 import *`, `from . import ñandú_模块`, `import paquete.ñandú_模块.パン`, and `import ｆｏｏ`, written in full-width letters, which Python reads as `foo` (PEP 3131).
///
/// Expected behavior:
/// - the imports are a star of `ñandú_模块`, the name `ñandú_模块` of one dot, the module `paquete.ñandú_模块.パン`, and the module `foo`, each at column 1 of its line.
#[test]
fn a_name_is_given_as_python_reads_it() {
    let facts = read(
        "from ñandú_模块 import *\nfrom . import ñandú_模块\nimport paquete.ñandú_模块.パン\nimport ｆｏｏ\n",
    );

    assert_eq!(
        imports(&facts),
        [
            import(
                Imported::Star {
                    origin: absolute("ñandú_模块")
                },
                1,
                1,
                vec![]
            ),
            import(from(relative(1, None), "ñandú_模块"), 2, 1, vec![]),
            import(module("paquete.ñandú_模块.パン"), 3, 1, vec![]),
            import(module("foo"), 4, 1, vec![]),
        ]
    );
}

/// An import statement that names nothing gives no import, and the file is refused there.
///
/// Scenario: the members are three files of one statement that the grammar refuses: `from import a`, which writes no origin; `import`, which names no module; and `from a import`, which names nothing of its origin.
///
/// Expected behavior:
/// - each file's parse status is refused, at a place on line 1;
/// - none of the three gives an import.
#[test]
fn an_import_statement_that_names_nothing_gives_no_import() {
    let sources = ["from import a\n", "import\n", "from a import\n"];

    let read = sources.map(read);

    for (facts, source) in read.iter().zip(sources) {
        let ParseStatus::Invalid(places) = &facts.header.parse else {
            panic!("{source:?} is read as {:?}", facts.header.parse);
        };
        assert_eq!(
            places.first().map(|place| place.line.get()),
            Some(1),
            "{source:?}"
        );
        assert_eq!(facts.imports, [], "{source:?}");
    }
}

/// A statement that is read after a place that the grammar refuses keeps the line of its first word.
///
/// Scenario: a file of four statements: `import shop` on line 1; `from import cart` on line 2, which the grammar refuses; `import shop.cart` on line 4, after an empty line; and `from shop \` on line 5 with `import prices` on line 6.
///
/// Expected behavior:
/// - the file's parse status is refused, at a place on line 2;
/// - the imports read are three, placed at line 1, line 4 and line 5, each at column 1: the statements after the refused place stand on the lines on which the file has them.
#[test]
fn a_statement_read_after_a_place_that_the_grammar_refuses_keeps_its_line() {
    let source =
        "import shop\nfrom import cart\n\nimport shop.cart\nfrom shop \\\n    import prices\n";

    let facts = read(source);

    let ParseStatus::Invalid(places) = &facts.header.parse else {
        panic!("the file is read as {:?}", facts.header.parse);
    };
    assert_eq!(places.first().map(|place| place.line.get()), Some(2));
    let read: Vec<_> = facts.imports.iter().map(|import| import.place).collect();
    assert_eq!(read, [at(1, 1), at(4, 1), at(5, 1)]);
}
