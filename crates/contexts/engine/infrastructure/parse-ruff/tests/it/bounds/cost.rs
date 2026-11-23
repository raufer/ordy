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
