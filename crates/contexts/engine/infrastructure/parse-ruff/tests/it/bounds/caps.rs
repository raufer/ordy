// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a cap leaves out: each statement at the top past the bound, alone,
//! from its start to the start of the next statement at the top, with a cap
//! at its line; the reading goes on after it, and every place after it is
//! where the file has it. From the first place that is not well formed, the
//! rest of the file is one statement, as `src/syntax/depth.rs` says.

use facts::{Cap, ParseStatus};
use ordy_parse_ruff::extract;

use super::limits::{blocks, capped, found, modules};
use crate::given::{import, imports, module, read};

/// Returns a cap of the bound, 4,096, at each of `lines`.
fn caps(lines: &[u32]) -> Vec<Cap> {
    lines
        .iter()
        .map(|line| Cap::Depth {
            bound: 4_096,
            line: std::num::NonZeroU32::new(*line).unwrap_or(std::num::NonZeroU32::MIN),
        })
        .collect()
}

/// Returns a statement of one line that nests 1,025 parentheses deep, 4,100 units, past the bound.
fn deep(before: &str) -> String {
    format!("{before}{}0{}\n", "(".repeat(1_025), ")".repeat(1_025))
}

/// Each statement past the bound is left out alone, with a cap at its line, and every statement after it is read where it stands.
///
/// Scenario: a file of six lines: `import before`; on lines 2 and 3 an assignment of a string of 5,000 `é`, two bytes each, beside 1,024 parentheses, inside one more, 4,100 units; `import middle` on line 4; on line 5 an assignment that nests 1,025 parentheses; and `import after` on line 6.
///
/// Expected behavior:
/// - the file has two caps, of bound 4,096, at line 2 and at line 5, in that order;
/// - `before`, `middle` and `after` are read, each at column 1 of its own line, 1, 4 and 6;
/// - the file is valid: each statement left out is blank to the parser.
#[test]
fn each_statement_past_the_bound_is_left_out_alone_and_the_reading_goes_on() {
    let source = format!(
        "import before\nx = (\"{}\",\n{}0{})\nimport middle\n{}import after\n",
        "é".repeat(5_000),
        "(".repeat(1_024),
        ")".repeat(1_024),
        deep("y = ")
    );

    let facts = extract(source.as_bytes());

    assert_eq!(facts.header.caps, caps(&[2, 5]));
    assert_eq!(
        imports(&facts),
        [
            import(module("before"), 1, 1, vec![]),
            import(module("middle"), 4, 1, vec![]),
            import(module("after"), 6, 1, vec![]),
        ]
    );
    assert_eq!(facts.header.parse, ParseStatus::Valid);
}

/// The last statement of a file is left out with a cap at its line where it passes the bound, and what stands before it is read.
///
/// Scenario: a file holds `import before` and then a statement that nests 1,025 parentheses, the last of the file.
///
/// Expected behavior:
/// - the file has one cap, of bound 4,096, at line 2;
/// - `before` is read.
#[test]
fn the_last_statement_past_the_bound_is_left_out_with_a_cap() {
    let source = format!("import before\n{}", deep("x = "));

    let facts = extract(source.as_bytes());

    assert_eq!(found(&facts), (caps(&[2]), modules(&["before"])));
}

/// After a statement left out, a text that is not well formed is read where it could not pass the bound, and left out to the end of the file where it could.
///
/// Scenario: two files that open with `import before`, a statement that nests 1,025 parentheses on line 2, and `import middle` on line 3, and then hold a line `)`, which closes nothing and makes the rest not well formed: in the first, `import after` follows it; in the second, `x = ` and 5,000 `not` before `a`, then `import after`.
///
/// Expected behavior:
/// - the first file has one cap, at line 2, and `before`, `middle` and `after` are read;
/// - the second has two caps, at line 2 and at line 4, where the rest of the file is left out, and `before` and `middle` are read.
#[test]
fn a_text_not_well_formed_after_a_statement_left_out_is_weighed_on_its_own() {
    let opening = format!("import before\n{}import middle\n)\n", deep("x = "));
    let light = format!("{opening}import after\n");
    let heavy = format!("{opening}x = {}a\nimport after\n", "not ".repeat(5_000));

    let read_light = extract(light.as_bytes());
    let read_heavy = extract(heavy.as_bytes());

    assert_eq!(
        found(&read_light),
        (caps(&[2]), modules(&["before", "middle", "after"]))
    );
    assert_eq!(
        found(&read_heavy),
        (caps(&[2, 4]), modules(&["before", "middle"]))
    );
}

/// The place of a statement read after one left out is where the file has it, its columns counted in characters.
///
/// Scenario: a file whose first statement nests 1,025 parentheses around a string of 1,000 `é`, and whose second line is `x = "é"; import after`, an import after a string of one character of two bytes.
///
/// Expected behavior:
/// - the file has one cap, at line 1;
/// - `after` is read at line 2, column 10, the tenth character of its line.
#[test]
fn a_place_after_a_statement_left_out_is_where_the_file_has_it() {
    let source = format!(
        "{}\"{}\"{}\nx = \"é\"; import after\n",
        "(".repeat(1_025),
        "é".repeat(1_000),
        ")".repeat(1_025)
    );

    let facts = extract(source.as_bytes());

    assert_eq!(facts.header.caps, caps(&[1]));
    assert_eq!(imports(&facts), [import(module("after"), 2, 10, vec![])]);
}

/// The lines of a statement left out are kept as the file ends them, so that a line after it is where the file has it, whichever line ends the file writes.
///
/// Scenario: two files of `import before`, a statement that nests 1,025 parentheses, and `import after`. In the first, every line ends with a carriage return and a line feed, and the statement spans two lines, its outer parenthesis open across the first line end. In the second, every line ends with a bare carriage return.
///
/// Expected behavior:
/// - the first file has one cap, at line 2, and reads `before` at line 1 and `after` at line 4;
/// - the second has one cap, at line 2, and reads `before` at line 1 and `after` at line 3.
#[test]
fn the_lines_of_a_statement_left_out_are_kept_as_the_file_ends_them() {
    let fed = format!(
        "import before\r\nx = (\r\n{}0{})\r\nimport after\r\n",
        "(".repeat(1_024),
        ")".repeat(1_024)
    );
    let returned = format!("import before\r{}\rimport after\r", deep("x = ").trim_end());

    let read_fed = extract(fed.as_bytes());
    let read_returned = extract(returned.as_bytes());

    assert_eq!(read_fed.header.caps, caps(&[2]));
    assert_eq!(
        imports(&read_fed),
        [
            import(module("before"), 1, 1, vec![]),
            import(module("after"), 4, 1, vec![]),
        ]
    );
    assert_eq!(read_returned.header.caps, caps(&[2]));
    assert_eq!(
        imports(&read_returned),
        [
            import(module("before"), 1, 1, vec![]),
            import(module("after"), 3, 1, vec![]),
        ]
    );
}

/// A line whose indentation the lexer refuses stays in the statement left out that holds it.
///
/// Scenario: two files hold `import before`; then, from line 2, an `if` whose body nests 1,025 parentheses on line 3, holds a deeper line, and then a line indented six spaces, an indentation that no line before it has, that assigns `z`; then `import after`. In the second, a backslash and a line end stand before the six spaces, which continue the line's indentation.
///
/// Expected behavior:
/// - each file has one cap, at line 2;
/// - of each, `before` and `after` are read, and no definition: the assignment to `z` is left out with the `if`.
#[test]
fn a_line_whose_indentation_is_refused_stays_in_the_statement_left_out() {
    let files = ["", "\\\n"].map(|continued| {
        format!(
            "import before\nif a:\n{}        b\n{continued}      z = 1\nimport after\n",
            deep("    x = ")
        )
    });

    for source in &files {
        let facts = extract(source.as_bytes());

        assert_eq!(
            found(&facts),
            (caps(&[2]), modules(&["before", "after"])),
            "{:?}",
            source.get(source.len() - 30..)
        );
        assert_eq!(
            facts.definitions,
            [],
            "{:?}",
            source.get(source.len() - 30..)
        );
    }
}

/// Nesting far past the bound is answered at once, with a cap, and never read by the parser.
///
/// Scenario: the members are six files whose first statement nests far past the bound: 100,000 parentheses; 100,000 `not`; 100,000 `+`; 100,000 calls of a call; 3,000 blocks, each indented one space more than the last; and a square bracket that is never closed, with 3,000 such blocks written inside it, which the parser reads as blocks once it gives the bracket up.
///
/// Expected behavior:
/// - each file has one cap, of bound 4,096, at line 1;
/// - none holds an import or a definition, and none is read past its first line, so none has a place that the grammar refuses.
#[test]
fn nesting_far_past_the_bound_is_answered_with_a_cap() {
    let far = 100_000;
    let files = [
        format!("{}0{}\n", "(".repeat(far), ")".repeat(far)),
        format!("{}a\n", "not ".repeat(far)),
        format!("{}a\n", "a + ".repeat(far)),
        format!("a{}\n", "()".repeat(far)),
        blocks(3_000),
        format!("x = [\n{}", blocks(3_000)),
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
