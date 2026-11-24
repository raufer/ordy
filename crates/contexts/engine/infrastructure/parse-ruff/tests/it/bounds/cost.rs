// SPDX-License-Identifier: MIT OR Apache-2.0
//! The time that a reading takes grows with the size of the file, and never
//! with its square: each test here reads a file large enough that a step
//! taken once for each pair of its parts would not end within the time that
//! a test is given.

use ordy_parse_ruff::extract;

use crate::given::at;

/// Returns a statement of one line that nests 1,025 parentheses deep, past the bound.
fn deep() -> String {
    format!("x = {}0{}\n", "(".repeat(1_025), ")".repeat(1_025))
}

/// A place on a long line is found without counting the line again for each place.
///
/// Scenario: a file of one line holds an assignment of a string of 4,000,000 characters, `x = "aaa…";`, and after it 100,000 assignments, `a=1;`, with no line end but its last: each definition's place asks the column of its name, the characters before it on the line, of which there are four million and more.
///
/// Expected behavior:
/// - the file is read whole, with 100,001 definitions;
/// - the first is at line 1 column 1, the second at column 4,000,008, after the string and its statement, and the last at column 4,400,004.
#[test]
fn a_place_on_a_long_line_is_found_without_counting_the_line_again() {
    let text = format!(
        "x = \"{}\";{}",
        "a".repeat(4_000_000),
        "a=1;".repeat(100_000)
    );

    let facts = extract(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(facts.definitions.len(), 100_001);
    assert_eq!(
        facts.definitions.first().map(|definition| definition.place),
        Some(at(1, 1))
    );
    assert_eq!(
        facts.definitions.get(1).map(|definition| definition.place),
        Some(at(1, 4_000_008))
    );
    assert_eq!(
        facts.definitions.last().map(|definition| definition.place),
        Some(at(1, 4_400_004))
    );
}

/// A use is given to the imports that wait for it once, and never to each import of the name again.
///
/// Scenario: a file imports `x` on each of its first 100,000 lines, and then uses `x` on each of the next 100,000.
///
/// Expected behavior:
/// - the file is read whole, with 100,000 imports;
/// - each import's bound name is first used at line 100,001 column 1, the first use written after it.
#[test]
fn a_use_is_given_to_the_imports_that_wait_for_it_once() {
    let text = format!("{}{}", "import x\n".repeat(100_000), "x\n".repeat(100_000));

    let facts = extract(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(facts.imports.len(), 100_000);
    assert!(
        facts
            .imports
            .iter()
            .all(|import| import.used_while_loading == Some(at(100_001, 1)))
    );
}

/// A comprehension's own names are looked up, and never looked through.
///
/// Scenario: a file imports `n0` on line 1, and on line 2 holds a list comprehension that binds 100,000 names, `n0` first, in one target, and reads each of them in its element.
///
/// Expected behavior:
/// - the file is read whole, with its one import;
/// - the import has no use while the module loads: each name read in the element is the comprehension's own.
#[test]
fn a_comprehension_s_own_names_are_looked_up_and_never_looked_through() {
    let own: Vec<String> = (0..100_000).map(|name| format!("n{name}")).collect();
    let own = own.join(", ");
    let text = format!("import n0\ny = [({own}) for ({own}) in z]\n");

    let facts = extract(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(facts.imports.len(), 1);
    assert_eq!(
        facts
            .imports
            .first()
            .map(|import| import.used_while_loading),
        Some(None)
    );
}

/// A run of lines continued by backslashes, in a text that is not well formed, is one indentation, read once.
///
/// Scenario: a file's first line is `)`, which closes nothing and makes the text not well formed; then 2,000,000 lines that each hold a backslash alone, which continues the line, and then `import after`. The line after `)` is written with an indentation of all of them, and no line end inside it starts a line: a reading that read an indentation again at each of them would read the run once for each line.
///
/// Expected behavior:
/// - the file hits no cap: the run is one indentation, which counts two;
/// - `import after` is read, at line 2,000,002 column 1.
#[test]
fn a_run_of_continued_lines_is_one_indentation_read_once() {
    let text = format!(")\n{}import after\n", "\\\n".repeat(2_000_000));

    let facts = extract(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(
        facts
            .imports
            .iter()
            .map(|import| (import.binds(), import.place))
            .collect::<Vec<_>>(),
        [(Some("after"), at(2_000_002, 1))]
    );
}

/// Many statements left out are each followed to their end without the rest of the file being looked through again.
///
/// Scenario: a file holds 3,000 groups of three lines, every line ended by a line feed and none by a carriage return: a statement that nests 1,025 parentheses, an assignment of a string of 24,000 characters to `s`, and `import m0`, `import m1` and so on. A reading that looked through the rest of the file for a line end of either kind at each statement left out would pass its 78 megabytes 3,000 times.
///
/// Expected behavior:
/// - the file has 3,000 caps, the first at line 1 and the last at line 8,998;
/// - 3,000 imports are read, `m0` at line 3 and `m2999` at line 9,000.
#[test]
fn many_statements_left_out_are_followed_without_looking_through_the_file_again() {
    let string = format!("s = \"{}\"\n", "a".repeat(24_000));
    let mut text = String::new();
    for number in 0..3_000 {
        text.push_str(&deep());
        text.push_str(&string);
        text.push_str("import m");
        text.push_str(&number.to_string());
        text.push('\n');
    }

    let facts = extract(text.as_bytes());

    let lines: Vec<u32> = facts
        .header
        .caps
        .iter()
        .map(|cap| match cap {
            facts::Cap::Depth { line, .. } => line.get(),
        })
        .collect();
    assert_eq!(
        (lines.len(), lines.first(), lines.last()),
        (3_000, Some(&1), Some(&8_998))
    );
    let places: Vec<_> = facts
        .imports
        .iter()
        .map(|import| (import.binds(), import.place))
        .collect();
    assert_eq!(
        (places.len(), places.first(), places.last()),
        (
            3_000,
            Some(&(Some("m0"), at(3, 1))),
            Some(&(Some("m2999"), at(9_000, 1)))
        )
    );
}
