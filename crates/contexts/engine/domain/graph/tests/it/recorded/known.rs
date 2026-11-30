// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking where no root is given, measured against the fold of Python's recorded answers with the own project first: held to the table of known differences that the reference model keeps for it.

use model::recorded::{KNOWN, Policy, measure, outside};

use super::{FILES, linked_by_projects, recording};

/// Returns, over the families whose name opens with one of `openings`,
/// what measuring linking where no root is given against the fold with
/// the own project first finds: each line of what is outside the model's
/// table of known differences; each statement that differs in a way of
/// no class; and how many statements were measured.
fn measured(openings: &[&str]) -> (Vec<String>, Vec<String>, usize) {
    let (mut beyond, mut unclassed, mut statements) = (Vec::new(), Vec::new(), 0_usize);
    let names = FILES.iter().map(|(name, _)| *name);
    let opens = |name: &&str| openings.iter().any(|opening| name.starts_with(opening));
    for family in names.filter(opens) {
        let recording = recording(family);
        let found = measure(&recording, &Policy::OwnFirst, linked_by_projects);
        beyond.extend(outside(KNOWN, family, &found));
        unclassed.extend(found.unclassed);
        statements = statements.saturating_add(found.statements);
    }
    (beyond, unclassed, statements)
}

/// Where no root is given, linking reads each recorded statement asked from a fourth root, and each of the trees made by hand, as the fold says, or differs from it as the model's table of known differences counts.
///
/// Scenario: The seven recorded files of the reference model's `tests/python/` whose trees are asked from a fourth root or made by hand are read. Each tree is given to `link` with no root given, each of its projects rooted as the tree's description says, and what the frozen graph gives each file asked is measured against the fold of that file's recorded answers over the orders that are allowed with its own project first, and held to the model's table of known differences.
///
/// Expected behavior:
/// - nothing is outside the table: in each class and each file, as many statements differ as the table counts, no more and no fewer;
/// - no statement differs in a way that is of no class, and each has its reading and its fold;
/// - every file asked of every tree is measured, 2,138 of them.
#[test]
fn where_no_root_is_given_linking_differs_from_the_fold_as_the_table_counts_from_a_fourth_root() {
    let (beyond, unclassed, statements) = measured(&["first", "under-", "hand"]);

    assert_eq!(beyond, Vec::<String>::new());
    assert_eq!(unclassed, Vec::<String>::new());
    assert_eq!(statements, 2138);
}

/// Where no root is given, linking reads each recorded statement asked from the places, and each of the trees whose fourth root stands anywhere, as the fold says, or differs from it as the model's table of known differences counts.
///
/// Scenario: The eleven recorded files of the reference model's `tests/python/` whose trees are asked from the places, or have their fourth root in every place of an order, are read. Each tree is given to `link` with no root given, each root a project of its own, and what the frozen graph gives each file asked is measured against the fold of that file's recorded answers over the orders that are allowed with its own project first, and held to the model's table of known differences.
///
/// Expected behavior:
/// - nothing is outside the table: in each class and each file, as many statements differ as the table counts, no more and no fewer;
/// - no statement differs in a way that is of no class, and each has its reading and its fold;
/// - every file asked of every tree is measured: 714 of a first part, 3,300 of a part inside an outer package, and 53 of the trees whose fourth root stands anywhere.
#[test]
fn where_no_root_is_given_linking_differs_from_the_fold_as_the_table_counts_from_the_places() {
    let (beyond, unclassed, statements) = measured(&["own-", "anywhere"]);

    assert_eq!(beyond, Vec::<String>::new());
    assert_eq!(unclassed, Vec::<String>::new());
    assert_eq!(statements, 714 + 3300 + 53);
}
