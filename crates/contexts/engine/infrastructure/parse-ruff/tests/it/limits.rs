// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bound on nesting: a statement at the bound is read, and one past it
//! ends the reading with a cap at its line. Each source is built to a depth
//! that its test states, counted as `src/syntax/depth.rs` counts it, in
//! units: two for each indented block, and for each line inside a bracket
//! that is indented more than the line before; one for an operator, a
//! colon, a keyword of an expression and an opening bracket, since the last
//! comma of its level; two for `lambda`, and for a keyword that no
//! expression continues past; three more for a bracket while it is open,
//! and one for an f-string.

use std::num::NonZeroU32;

use facts::{Cap, Facts, Guard, Imported, ParseStatus};
use importa_parse_ruff::{DEPTH, extract};

use crate::given::{guard, import, module, read};

/// The stack that a reading at the bound fits in, in bytes: 1 MiB.
const STACK: usize = 1 << 20;

/// Returns the cap of a file whose statement on `line` nests past the bound.
fn capped(line: u32) -> Vec<Cap> {
    vec![Cap::Depth {
        bound: 384,
        line: NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN),
    }]
}

/// Returns a file of three statements: `import before` on line 1, then
/// `statement`, which ends in a line end, then `import after`.
fn between(statement: &str) -> String {
    format!("import before\n{statement}import after\n")
}

/// Returns `levels` nested `if x:` blocks, each indented one space more
/// than the one around it, the innermost holding `import deep`: a statement
/// whose depth is two for each block and two for the keyword `import`.
fn blocks(levels: usize) -> String {
    let mut text = String::new();
    for level in 0..levels {
        text.push_str(&" ".repeat(level));
        text.push_str("if x:\n");
    }
    text.push_str(&" ".repeat(levels));
    text.push_str("import deep\n");
    text
}

/// Returns the lines of the caps of `facts`, and the modules that its
/// imports name.
fn found(facts: &Facts) -> (Vec<Cap>, Vec<String>) {
    let modules = facts
        .imports
        .iter()
        .filter_map(|import| match &import.imported {
            Imported::Module { module, .. } => Some(module.clone()),
            Imported::Name { .. } | Imported::Star { .. } => None,
        })
        .collect();
    (facts.header.caps.clone(), modules)
}

/// The bound on nesting is 384 units.
///
/// Scenario: the crate's constant is read.
///
/// Expected behavior:
/// - `DEPTH` is 384, the number that every other test of this file builds its sources to.
#[test]
fn the_bound_on_nesting_is_384_units() {
    let bound = DEPTH;

    assert_eq!(bound, 384);
}

/// A statement under as many blocks as the bound admits is read, and one block more ends the reading with a cap at the statement's line.
///
/// Scenario: two files of three statements: `import before`, then nested `if x:` blocks around `import deep`, starting on line 2, then `import after`. The first has 191 blocks, so that the innermost import is 384 deep, two for each block and two for its keyword; the second has 192 blocks, 386 deep.
///
/// Expected behavior:
/// - the first file hits no cap, and its three imports are read, the middle one in 191 guards, at line 193 and column 192;
/// - the second file has one cap, of bound 384, at line 2, where the statement that is too deep starts;
/// - of the second file, `import before` alone is read: the deep statement and what follows it are not in the facts;
/// - both files are valid, as far as each was read.
#[test]
fn a_statement_at_the_bound_is_read_and_one_block_more_is_a_cap_at_its_line() {
    let at_bound = read(&between(&blocks(191)));
    let past = read(&between(&blocks(192)));

    assert_eq!(
        found(&at_bound),
        (vec![], modules(&["before", "deep", "after"]))
    );
    assert_eq!(
        at_bound.imports.get(1),
        Some(&import(
            module("deep"),
            193,
            192,
            vec![guard(Guard::If); 191]
        ))
    );
    assert_eq!(found(&past), (capped(2), modules(&["before"])));
    assert_eq!(
        (at_bound.header.parse, past.header.parse),
        (ParseStatus::Valid, ParseStatus::Valid)
    );
}

/// Returns `names` as owned texts.
fn modules(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// One way of nesting an expression: its name, the most levels of it that a
/// statement at the bound holds, and the statement of so many levels, on
/// one line that ends in a line end.
type Way = (&'static str, usize, fn(usize) -> String);

/// Each way of nesting an expression, with the levels that the bound
/// admits. A bracket inside a bracket counts four, so 96 fit; an operator
/// counts one, so 384 fit; a call of a call counts one once it is closed,
/// and its last bracket three more while it is open, so 381 fit; a `lambda`
/// with its colon counts three, so 128 fit; a conditional expression with
/// its `if` and its `else` counts two, so 192 fit; a dict with its colon, an assignment expression
/// with its `:=`, and an f-string or a t-string with its field count five,
/// so 76 fit, 380 deep; and a `yield` counts two, in a function whose
/// block counts two and after an assignment that counts one, so 190 fit,
/// 383 deep.
const WAYS: [Way; 19] = [
    ("parentheses", 96, |levels| {
        format!("{}0{}\n", "(".repeat(levels), ")".repeat(levels))
    }),
    ("square brackets", 96, |levels| {
        format!("{}{}\n", "[".repeat(levels), "]".repeat(levels))
    }),
    ("braces", 96, |levels| {
        format!("{}0{}\n", "{".repeat(levels), "}".repeat(levels))
    }),
    ("a call inside a call", 96, |levels| {
        format!("{}{}\n", "f(".repeat(levels), ")".repeat(levels))
    }),
    ("a subscript inside a subscript", 96, |levels| {
        format!("{}0{}\n", "a[".repeat(levels), "]".repeat(levels))
    }),
    ("not", 384, |levels| format!("{}a\n", "not ".repeat(levels))),
    ("a minus sign", 384, |levels| {
        format!("{}a\n", "-".repeat(levels))
    }),
    ("plus", 384, |levels| {
        format!("{}a\n", "a + ".repeat(levels))
    }),
    ("power", 384, |levels| {
        format!("{}a\n", "a ** ".repeat(levels))
    }),
    ("an attribute of an attribute", 384, |levels| {
        format!("a{}\n", ".b".repeat(levels))
    }),
    ("a call of a call", 381, |levels| {
        format!("a{}\n", "()".repeat(levels))
    }),
    ("a subscript of a subscript", 381, |levels| {
        format!("a{}\n", "[0]".repeat(levels))
    }),
    ("lambda", 128, |levels| {
        format!("{}0\n", "lambda: ".repeat(levels))
    }),
    ("a conditional expression", 192, |levels| {
        format!("{}c\n", "a if b else ".repeat(levels))
    }),
    ("a dict inside a dict", 76, |levels| {
        format!("{}0{}\n", "{0: ".repeat(levels), "}".repeat(levels))
    }),
    ("an assignment expression", 76, |levels| {
        format!("{}0{}\n", "(y := ".repeat(levels), ")".repeat(levels))
    }),
    ("an f-string", 76, |levels| {
        format!("{}x{}\n", "f\"{".repeat(levels), "}\"".repeat(levels))
    }),
    ("a t-string", 76, |levels| {
        format!("{}x{}\n", "t\"{".repeat(levels), "}\"".repeat(levels))
    }),
    ("yield", 190, |levels| {
        format!("def f():\n    x = {}a\n", "yield ".repeat(levels))
    }),
];

/// Each way of nesting an expression is read at the bound, and is a cap one level past it.
///
/// Scenario: the members are nineteen ways of nesting, each written as the middle statement of two files, between `import before` and `import after`: with the most levels that the bound admits, and with one level more. Parentheses, square brackets, braces, a call inside a call and a subscript inside a subscript: 96 levels and 97. `not`, a minus sign, `+`, `**` and an attribute of an attribute: 384 and 385. A call of a call and a subscript of a subscript: 381 and 382. A `lambda`: 128 and 129. A conditional expression: 192 and 193. A dict inside a dict, an assignment expression, an f-string and a t-string: 76 and 77. A `yield` before a `yield`, in a function: 190 and 191.
///
/// Expected behavior:
/// - with the most levels that the bound admits, each file hits no cap, and `before` and `after` are both read;
/// - with one level more, each file has one cap, of bound 384, at line 2, and `before` alone is read.
#[test]
fn each_way_of_nesting_an_expression_is_read_at_the_bound_and_a_cap_one_past_it() {
    for (way, levels, statement) in WAYS {
        let at_bound = read(&between(&statement(levels)));
        let past = read(&between(&statement(levels + 1)));

        assert_eq!(
            found(&at_bound),
            (vec![], modules(&["before", "after"])),
            "{way}"
        );
        assert_eq!(found(&past), (capped(2), modules(&["before"])), "{way}");
    }
}

/// What stands beside what came before it is not nested in it: a long file of shallow statements is read whole.
///
/// Scenario: a file holds, between `import before` and `import after`, eight statements that are each long and shallow: a list of 1,000 items `a + a`, apart by commas; a call with 1,000 such arguments; 1,000 statements `a + a` on one line, apart by semicolons; 500 string literals side by side in parentheses; an f-string of 1,000 fields; a call of 1,000 f-strings side by side; 300 blocks `if x:` of one line each, one after the other; and an `if` with 500 `elif` clauses. Each holds more than the bound in tokens, and none is more than a few units deep.
///
/// Expected behavior:
/// - the file hits no cap;
/// - `before` and `after` are both read.
#[test]
fn what_stands_beside_what_came_before_it_is_not_nested_in_it() {
    let statements = [
        format!("x = [{}]\n", "a + a, ".repeat(1_000)),
        format!("f({})\n", "a + a, ".repeat(1_000)),
        format!("{}a\n", "a + a; ".repeat(1_000)),
        format!("x = ({})\n", "\"s\" ".repeat(500)),
        format!("x = f\"{}\"\n", "{a}".repeat(1_000)),
        format!("f({})\n", "f\"{a}\" ".repeat(1_000)),
        "if x:\n    y = 1\n".repeat(300),
        format!("if x:\n    pass\n{}", "elif x:\n    pass\n".repeat(500)),
    ];

    let facts = read(&between(&statements.concat()));

    assert_eq!(found(&facts), (vec![], modules(&["before", "after"])));
}

/// A comma that is taken into what is being read starts no count again: between a `lambda` and its colon, and after `yield`.
///
/// Scenario: the members are two files whose second statement nests 384 levels through commas: `lambda a, b:` 384 times before `0`, where each comma stands among a lambda's parameters; and, in a function, `yield a,` 384 times before `a`, where each comma is taken into the tuple that the `yield` before it gives. Each level counts four, or three: at least three times the bound.
///
/// Expected behavior:
/// - each file has one cap, of bound 384, at line 2, where the statement starts;
/// - of each file, `before` alone is read.
#[test]
fn a_comma_taken_into_what_is_being_read_starts_no_count_again() {
    let lambdas = format!("x = {}0\n", "lambda a, b: ".repeat(384));
    let yields = format!("def f():\n    x = {}a\n", "yield a, ".repeat(384));

    let read_files = [lambdas, yields].map(|statement| read(&between(&statement)));

    for facts in &read_files {
        assert_eq!(found(facts), (capped(2), modules(&["before"])));
    }
}

/// Lines inside a bracket that are each indented more than the one before count as blocks, which is how the parser reads them where it takes the bracket for unclosed.
///
/// Scenario: two files whose second statement is `x = (`, then lines of `a,` that are each indented one space more than the line before, then `)`. The assignment and the open bracket count five, and each such line two. The first has 189 lines, 383 deep at the last; the second has 190, 385 deep.
///
/// Expected behavior:
/// - the first file hits no cap, and `before` and `after` are both read;
/// - the second file has one cap, of bound 384, at line 2, and `before` alone is read.
#[test]
fn lines_inside_a_bracket_indented_each_more_than_the_last_count_as_blocks() {
    let stairs = |lines: usize| {
        let mut text = String::from("x = (\n");
        for line in 1..=lines {
            text.push_str(&" ".repeat(line));
            text.push_str("a,\n");
        }
        text.push_str(")\n");
        text
    };

    let at_bound = read(&between(&stairs(189)));
    let past = read(&between(&stairs(190)));

    assert_eq!(found(&at_bound), (vec![], modules(&["before", "after"])));
    assert_eq!(found(&past), (capped(2), modules(&["before"])));
}

/// The reading ends at the start of the whole statement at the top that is too deep: its decorators and its clauses are its own.
///
/// Scenario: the members are five files that each open with `import before` and hold, from line 2, a statement at the top with a part 97 parentheses deep in a block, 390 deep, and then `import after`: a `def` under a decorator, deep in its body; a `try` that imports `inside` and is deep in its `except`; a `try` that is deep in its `finally`; an `if` that is deep in its `elif`; and an `if` that is deep in its `else`.
///
/// Expected behavior:
/// - each file has one cap, of bound 384, at line 2: the line of the decorator, of the `try` and of the `if`, and not that of the `def` or of the clause;
/// - of each file, `before` alone is read: the import inside the `try` is left out with its statement;
/// - each file is valid as far as it was read, since what was read ends where a statement ends.
#[test]
fn the_reading_ends_at_the_start_of_the_whole_statement_that_is_too_deep() {
    let deep = format!("    {}0{}\n", "(".repeat(97), ")".repeat(97));
    let statements = [
        format!("@decorator\ndef f():\n{deep}"),
        format!("try:\n    import inside\nexcept E:\n{deep}"),
        format!("try:\n    pass\nfinally:\n{deep}"),
        format!("if a:\n    pass\nelif b:\n{deep}"),
        format!("if a:\n    pass\nelse:\n{deep}"),
    ];

    let read_files = statements.map(|statement| read(&between(&statement)));

    for facts in &read_files {
        assert_eq!(found(facts), (capped(2), modules(&["before"])));
        assert_eq!(facts.header.parse, ParseStatus::Valid);
    }
}

/// Nesting far past the bound is answered at once, with a cap, and never read by the parser.
///
/// Scenario: the members are six files whose first statement nests far past the bound: 100,000 parentheses; 100,000 `not`; 100,000 `+`; 100,000 calls of a call; 1,000 blocks, each indented one space more than the last; and a square bracket that is never closed, with 1,000 such blocks written inside it, which the parser reads as blocks once it gives the bracket up.
///
/// Expected behavior:
/// - each file has one cap, of bound 384, at line 1;
/// - none holds an import or a definition, and none is read past its first line, so none has a place that the grammar refuses.
#[test]
fn nesting_far_past_the_bound_is_answered_with_a_cap() {
    let far = 100_000;
    let files = [
        format!("{}0{}\n", "(".repeat(far), ")".repeat(far)),
        format!("{}a\n", "not ".repeat(far)),
        format!("{}a\n", "a + ".repeat(far)),
        format!("a{}\n", "()".repeat(far)),
        blocks(1_000),
        format!("x = [\n{}", blocks(1_000)),
    ];

    let read_files = files.map(|file| read(&file));

    for facts in &read_files {
        assert_eq!(facts.header.caps, capped(1));
        assert_eq!(
            (
                &facts.header.parse,
                facts.imports.len(),
                facts.definitions.len()
            ),
            (&ParseStatus::Valid, 0, 0)
        );
    }
}

/// A reading at the bound fits a stack of 1 MiB, in each way of nesting.
///
/// Scenario: each way of nesting with the most levels that the bound admits, the nineteen expressions and 191 blocks, is read on a thread whose stack is 1 MiB, in the build that the tests run, which is not optimised and spends the most stack.
///
/// Expected behavior:
/// - the thread ends, having read each file with no cap.
#[test]
fn a_reading_at_the_bound_fits_a_stack_of_1_mib() {
    let files: Vec<String> = WAYS
        .iter()
        .map(|(_, levels, statement)| statement(*levels))
        .chain([blocks(191)])
        .collect();

    let reading = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || {
            files
                .iter()
                .map(|file| extract(file.as_bytes()).header.caps.len())
                .sum::<usize>()
        })
        .unwrap()
        .join();

    assert_eq!(reading.ok(), Some(0));
}
