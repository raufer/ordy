// SPDX-License-Identifier: MIT OR Apache-2.0
//! Forms that the parser reads in a loop: the dots of an import's module
//! names weigh nothing where the import statement starts its line, as
//! `src/syntax/dotted.rs` says, and one each elsewhere, where the parser may
//! read them as attributes; `|` between a `case` pattern's alternatives and
//! the `not` of `not in` and `is not` weigh one each, as
//! `src/syntax/depth.rs` says, since the same tokens nest where the parser
//! reads a text with a syntax error.

use super::limits::{between, capped, found, modules};
use crate::given::read;

/// One statement that a test writes with so many parts, and the most parts
/// that the bound admits.
type Member = (fn(usize) -> String, usize);

/// Returns a module's name of 5,001 parts, `a.a.….a`: 5,000 dots, more
/// than the bound has units.
fn dotted() -> String {
    format!("{}a", "a.".repeat(5_000))
}

/// The dots of an import that starts its line weigh nothing: a module's name of 5,000 dots is read whole.
///
/// Scenario: a file holds, between `import before` and `import after`, ten import statements that each name a module of 5,000 dots, and so have more dots than the bound has units, each starting its line or following a semicolon that ends a statement. Eight name `a.a.….a`: `import` of it; `lazy import` of it; `import b as c,` before it and `as d` after it; `x = 1;` before `import` of it; `import` of it in the block of an `if`; `from` it `import b`; `lazy from` it `import b`; and `from ....` and it `import b`, whose level the lexer gives as `...` and a dot. Then `from` 5,000 dots written apart `import b`; and `import` of a name whose parts are the four soft keywords, `match.case.type.lazy.` 1,250 times before `a`. A second file is `import` of `a.a.….a` alone, the first statement of the file.
///
/// Expected behavior:
/// - the file hits no cap;
/// - the modules that `import` names are read in the order written: `before`, the long name twice, `b`, the long name three times, the name of soft keywords, and `after`;
/// - the four statements that `from` starts are read too: thirteen imports in all;
/// - the second file hits no cap, and its one import is read.
#[test]
fn the_dots_of_an_import_that_starts_its_line_weigh_nothing() {
    let name = dotted();
    let soft = format!("{}a", "match.case.type.lazy.".repeat(1_250));
    let statements = [
        format!("import {name}\n"),
        format!("lazy import {name}\n"),
        format!("import b as c, {name} as d\n"),
        format!("x = 1; import {name}\n"),
        format!("if x:\n    import {name}\n"),
        format!("from {name} import b\n"),
        format!("lazy from {name} import b\n"),
        format!("from ....{name} import b\n"),
        format!("from {}import b\n", ". ".repeat(5_000)),
        format!("import {soft}\n"),
    ];

    let facts = read(&between(&statements.concat()));
    let first = read(&format!("import {name}\n"));

    let long = name.as_str();
    let named = [
        "before",
        long,
        long,
        "b",
        long,
        long,
        long,
        soft.as_str(),
        "after",
    ];
    assert_eq!(found(&facts), (vec![], modules(&named)));
    assert_eq!(facts.imports.len(), 13);
    assert_eq!(found(&first), (vec![], modules(&[long])));
}

/// A dot of an import that does not start its line weighs one, as a dot of an attribute does.
///
/// Scenario: the members are seven files that each hold, between `import before` and `import after`, one statement with a name of 5,000 dots, `a.a.….a`, or a line of dots, where the parser may read the dots as attributes: `import` of it after the colon of `if x:` on the same line; `x.import` before it, where `import` is read as a name; `x = yield from` it, in the body of a function; and three that leave the grammar of an import before the dots: `import a as b` and then 5,000 times `.b`, `from a import` it, and `import a` before it with no comma. The seventh holds `.a` 400,000 times on the line after `import before`, which the end of that import's line leaves outside it.
///
/// Expected behavior:
/// - each file has one cap, of bound 4,096, at line 2, where its statement starts;
/// - of each file, `before` and `after` are read: the statement left out is the one with the dots.
#[test]
fn a_dot_of_an_import_that_does_not_start_its_line_weighs_one() {
    let name = dotted();
    let members = [
        format!("if x: import {name}\n"),
        format!("x.import {name}\n"),
        format!("def f():\n    x = yield from {name}\n"),
        format!("import a as b{}\n", ".b".repeat(5_000)),
        format!("from a import {name}\n"),
        format!("import a {name}\n"),
        format!("{}\n", ".a".repeat(400_000)),
    ];

    for statement in &members {
        let facts = read(&between(statement));

        assert_eq!(
            found(&facts),
            (capped(2), modules(&["before", "after"])),
            "{:?}",
            statement.get(..20)
        );
    }
}

/// A flat form that the tokens cannot tell from nesting weighs one: `|` between a pattern's alternatives, and the `not` of `not in` and of `is not`.
///
/// Scenario: the members are three statements, each written as the middle statement of two files, between `import before` and `import after`, with the most parts that the bound admits and with one part more: a `match` whose `case`, written with one indentation, which counts two, joins `1 | ` 4,094 times and 4,095 times before a last `1`; and `x = a` before ` not in a`, and before ` is not a`, each 4,096 times and 4,097 times.
///
/// Expected behavior:
/// - with the most parts, the file hits no cap, and `before` and `after` are both read;
/// - with one part more, the file has one cap, of bound 4,096, at line 2, and `before` and `after` are read.
#[test]
fn a_flat_form_that_the_tokens_cannot_tell_from_nesting_weighs_one() {
    let members: [Member; 3] = [
        (
            |parts| {
                format!(
                    "match v:\n    case {}1:\n        pass\n",
                    "1 | ".repeat(parts)
                )
            },
            4_094,
        ),
        (
            |parts| format!("x = a{}\n", " not in a".repeat(parts)),
            4_096,
        ),
        (
            |parts| format!("x = a{}\n", " is not a".repeat(parts)),
            4_096,
        ),
    ];

    for (statement, most) in members {
        let at_bound = read(&between(&statement(most)));
        let past = read(&between(&statement(most + 1)));

        assert_eq!(
            found(&at_bound),
            (vec![], modules(&["before", "after"])),
            "{most}"
        );
        assert_eq!(
            found(&past),
            (capped(2), modules(&["before", "after"])),
            "{most}"
        );
    }
}
