// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking under given roots held to Python's recorded answers of the files asked from the places, and of the trees whose fourth root stands in every place of an order.

use super::held;

/// Returns what holding linking to the recorded files of `families`
/// finds: each statement at odds, how many were judged, and how many the
/// families ask.
fn held_to(families: &[&str]) -> (Vec<String>, usize, usize) {
    let (mut odds, mut judged, mut asked) = (Vec::new(), 0_usize, 0_usize);
    for family in families {
        let (of_family, statements) = held(family);
        odds.extend(of_family.odds);
        judged = judged.saturating_add(of_family.judged);
        asked = asked.saturating_add(statements);
    }
    (odds, judged, asked)
}

/// Under roots given in each order, linking reads each recorded statement asked from the places of a first part, and each of the trees whose fourth root stands anywhere, as Python answered it.
///
/// Scenario: Two recorded files of the reference model's `tests/python/` are read: what Python loaded for each of the 21 files asked from the tops of the three places of the 34 trees of a first part, on each of the six orders; and for each file asked of six trees of the grid whose fourth root is a root like the three, on each of the 24 orders of four roots. Each tree is given to `link` with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement asked from the places is at odds, and each of the 4,284 is judged;
/// - none of the trees whose fourth root stands anywhere, and each of the 1,272 is judged.
#[test]
fn linking_reads_each_recorded_statement_asked_from_the_places_of_a_first_part_as_python_answered()
{
    let from_the_places = held_to(&["own-first"]);
    let anywhere = held_to(&["anywhere"]);

    assert_eq!(from_the_places, (Vec::new(), 4284, 4284));
    assert_eq!(anywhere, (Vec::new(), 1272, 1272));
}

/// Under roots given in each order, linking reads each recorded statement asked from the places inside an outer package whose name no `__init__.py` bears as Python answered it.
///
/// Scenario: Two recorded files of the reference model's `tests/python/` are read: what Python loaded for each of the 15 files asked from the places of the 35 trees of the grid in which each of three places holds a folder `ns` with no `__init__.py`, and `sub` inside it as one of five things, on each of the six orders: three files at the top of each place, and two inside its folder `ns` that ask by a relative name. Each tree is given to `link` with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the two files is at odds;
/// - each of the 3,150 is judged.
#[test]
fn linking_reads_each_statement_asked_from_the_places_inside_a_package_of_no_init() {
    let held = held_to(&["own-under-0-a", "own-under-0-b"]);

    assert_eq!(held, (Vec::new(), 3150, 3150));
}

/// Under roots given in each order, linking reads each recorded statement asked from the places inside an outer package whose name one `__init__.py` bears as Python answered it.
///
/// Scenario: Two recorded files of the reference model's `tests/python/` are read: what Python loaded for each of the 15 files asked from the places of the 75 trees of the grid in which each of three places holds a folder `ns`, with an `__init__.py` that extends its path in one of them, and `sub` inside it as one of five things, on each of the six orders. Each tree is given to `link` with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the two files is at odds;
/// - each of the 6,750 is judged.
#[test]
fn linking_reads_each_statement_asked_from_the_places_inside_a_package_of_one_init() {
    let held = held_to(&["own-under-1-a", "own-under-1-b"]);

    assert_eq!(held, (Vec::new(), 6750, 6750));
}

/// Under roots given in each order, linking reads each recorded statement asked from the places inside an outer package whose name two `__init__.py` bear as Python answered it.
///
/// Scenario: Three recorded files of the reference model's `tests/python/` are read: what Python loaded for each of the 15 files asked from the places of the 75 trees of the grid in which each of three places holds a folder `ns`, with an `__init__.py` that extends its path in two of them, and `sub` inside it as one of five things, on each of the six orders. Each tree is given to `link` with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the three files is at odds;
/// - each of the 6,750 is judged.
#[test]
fn linking_reads_each_statement_asked_from_the_places_inside_a_package_of_two_inits() {
    let held = held_to(&["own-under-2-a", "own-under-2-b", "own-under-2-c"]);

    assert_eq!(held, (Vec::new(), 6750, 6750));
}

/// Under roots given in each order, linking reads each recorded statement asked from the places inside an outer package whose name three `__init__.py` bear as Python answered it.
///
/// Scenario: Two recorded files of the reference model's `tests/python/` are read: what Python loaded for each of the 15 files asked from the places of the 35 trees of the grid in which each of three places holds a folder `ns` with an `__init__.py` that extends its path, and `sub` inside it as one of five things, on each of the six orders. Each tree is given to `link` with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the two files is at odds;
/// - each of the 3,150 is judged.
#[test]
fn linking_reads_each_statement_asked_from_the_places_inside_a_package_of_three_inits() {
    let held = held_to(&["own-under-3-a", "own-under-3-b"]);

    assert_eq!(held, (Vec::new(), 3150, 3150));
}
