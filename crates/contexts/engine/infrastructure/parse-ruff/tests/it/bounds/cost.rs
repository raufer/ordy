// SPDX-License-Identifier: MIT OR Apache-2.0
//! The time that a reading takes grows with the size of the file, and never
//! with its square: each test here reads a file large enough that a step
//! taken once for each pair of its parts would not end within the time that
//! a test is given.

use ordy_parse_ruff::extract;

use crate::given::at;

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
/// Scenario: a file imports `x` on each of its first 50,000 lines, and then uses `x` on each of the next 50,000. A reading that gave each use to every import of the name again, whether or not it waits, takes 55 seconds at this size, where a test may take 4.
///
/// Expected behavior:
/// - the file is read whole, with 50,000 imports;
/// - each import's bound name is first used at line 50,001 column 1, the first use written after it.
#[test]
fn a_use_is_given_to_the_imports_that_wait_for_it_once() {
    let text = format!("{}{}", "import x\n".repeat(50_000), "x\n".repeat(50_000));

    let facts = extract(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!(facts.imports.len(), 50_000);
    assert!(
        facts
            .imports
            .iter()
            .all(|import| import.used_while_loading == Some(at(50_001, 1)))
    );
}

/// A comprehension's own names are looked up, and never looked through.
///
/// Scenario: a file imports `n0` on line 1, and on line 2 holds a list comprehension that binds 50,000 names, `n0` first, in one target, and reads each of them in its element. A reading that looked each name up through the list of names takes more than three times the 4 seconds that a test may take at this size, and under a second if they are looked up in a map.
///
/// Expected behavior:
/// - the file is read whole, with its one import;
/// - the import has no use while the module loads: each name read in the element is the comprehension's own.
#[test]
fn a_comprehension_s_own_names_are_looked_up_and_never_looked_through() {
    const SIZE: usize = 50_000;
    let own: Vec<String> = (0..SIZE).map(|name| format!("n{name}")).collect();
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

/// A string and a chain are kept once by a lookup, and never by looking through those kept.
///
/// Scenario: a function holds 50,000 statements, each a distinct dotted string and a distinct chain on an imported name, `"a.b0"; m.c0`, and then each of them again. A reading that looked each text up through the strings and the chains kept so far would compare more than a billion pairs of texts at this size.
///
/// Expected behavior:
/// - the file is read whole, with 50,000 strings and 50,000 chains, each kept once;
/// - the last of each is at line 50,002, where the first run of statements ends.
#[test]
fn a_string_and_a_chain_are_kept_once_by_a_lookup() {
    const SIZE: usize = 50_000;
    let run = (0..SIZE)
        .map(|at| format!("    \"a.b{at}\"; m.c{at}\n"))
        .collect::<Vec<_>>()
        .concat();
    let text = format!("import m\ndef f():\n{run}{run}");

    let facts = extract(text.as_bytes());

    assert_eq!(facts.header.caps, []);
    assert_eq!((facts.strings.len(), facts.chains.len()), (SIZE, SIZE));
    assert_eq!(
        (
            facts.strings.last().map(|string| string.place),
            facts.chains.last().map(|chain| chain.place)
        ),
        (Some(at(50_002, 5)), Some(at(50_002, 17)))
    );
}
