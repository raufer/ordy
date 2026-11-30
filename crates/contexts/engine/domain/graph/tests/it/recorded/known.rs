// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking where no root is given, measured against the fold of Python's recorded answers with the own project first: held to the reference model's table of known differences, and to the model's own reading of each tree.

use std::collections::{BTreeMap, BTreeSet};

use model::recorded::{Gives, KNOWN, Policy, Tree, measure, outside};
use model::written::{module_name, read as read_codebase};

use super::{FILES, linked_by_projects, recording};

/// Returns what the reference model reads each file asked of `tree` as
/// giving where no root is given, each project rooted as the tree's
/// description says: what [`linked_by_projects`] returns of linking.
/// The model's own tests read a tree the same way, in code that stands
/// behind `cfg(test)` in the model's crate; it is repeated here so that
/// test support is public in neither crate.
fn modelled_by_projects(tree: &Tree) -> BTreeMap<String, Gives> {
    let codebase = tree.by_projects();
    let as_read = read_codebase(&codebase);
    let gives = |file: &String| {
        let to = |certainty| -> BTreeSet<String> {
            let edges = as_read.edges.iter().filter(|edge| edge.from == *file);
            let sure = edges.filter(|edge| edge.certainty == certainty);
            sure.map(|edge| edge.to.clone()).collect()
        };
        let certain = to(model::Certainty::Certain);
        let external = as_read.external.iter().filter(|edge| edge.file == *file);
        let missing = as_read.missing.iter().filter(|import| import.file == *file);
        let gives = Gives {
            module: module_name(file, &codebase),
            possible: to(model::Certainty::Possible)
                .difference(&certain)
                .cloned()
                .collect(),
            certain,
            external: external.map(|edge| edge.package.clone()).collect(),
            missing: missing.map(|import| import.name.clone()).collect(),
        };
        (file.clone(), gives)
    };
    tree.asked.iter().map(gives).collect()
}

/// Returns, over the families whose name opens with one of `openings`,
/// what measuring linking where no root is given against the fold with
/// the own project first finds: each line of what is outside the model's
/// table of known differences; each statement that differs in a way of
/// no class; how many statements were measured; and the name of each
/// tree that linking reads otherwise than the model does.
fn measured(openings: &[&str]) -> (Vec<String>, Vec<String>, usize, Vec<String>) {
    let (mut beyond, mut unclassed, mut statements) = (Vec::new(), Vec::new(), 0_usize);
    let mut apart = Vec::new();
    let names = FILES.iter().map(|(name, _)| *name);
    let opens = |name: &&str| openings.iter().any(|opening| name.starts_with(opening));
    for family in names.filter(opens) {
        let recording = recording(family);
        let found = measure(&recording, &Policy::OwnFirst, linked_by_projects);
        beyond.extend(outside(KNOWN, family, &found));
        unclassed.extend(found.unclassed);
        statements = statements.saturating_add(found.statements);
        let trees = recording.trees.iter().map(|recorded| &recorded.tree);
        let otherwise = trees.filter(|tree| linked_by_projects(tree) != modelled_by_projects(tree));
        apart.extend(otherwise.map(|tree| tree.name.clone()));
    }
    (beyond, unclassed, statements, apart)
}

/// Where no root is given, linking reads each recorded statement asked from a fourth root, and each of the trees made by hand, as the fold says, or differs from it as the model's table of known differences counts, and as the model reads it.
///
/// Scenario: The seven recorded files of the reference model's `tests/python/` whose trees are asked from a fourth root or made by hand are read. Each tree is given to `link` with no root given, each of its projects rooted as the tree's description says, and what the frozen graph gives each file asked is measured against the fold of that file's recorded answers over the orders that are allowed with its own project first, held to the model's table of known differences, and held to what the reference model reads of the same tree.
///
/// Expected behavior:
/// - nothing is outside the table: in each class and each file, as many statements differ as the table counts, no more and no fewer;
/// - no statement differs in a way that is of no class, and each has its reading and its fold;
/// - every file asked of every tree is measured, 2,138 of them;
/// - linking gives each file asked of each tree what the model gives it.
#[test]
fn where_no_root_is_given_linking_differs_from_the_fold_as_the_table_counts_from_a_fourth_root() {
    let (beyond, unclassed, statements, apart) = measured(&["first", "under-", "hand"]);

    assert_eq!(beyond, Vec::<String>::new());
    assert_eq!(unclassed, Vec::<String>::new());
    assert_eq!(statements, 2138);
    assert_eq!(apart, Vec::<String>::new());
}

/// Where no root is given, linking reads each recorded statement asked from the places, and each of the trees whose fourth root stands anywhere, as the fold says, or differs from it as the model's table of known differences counts, and as the model reads it.
///
/// Scenario: The eleven recorded files of the reference model's `tests/python/` whose trees are asked from the places, or have their fourth root in every place of an order, are read. Each tree is given to `link` with no root given, each root a project of its own, and what the frozen graph gives each file asked is measured against the fold of that file's recorded answers over the orders that are allowed with its own project first, held to the model's table of known differences, and held to what the reference model reads of the same tree.
///
/// Expected behavior:
/// - nothing is outside the table: in each class and each file, as many statements differ as the table counts, no more and no fewer;
/// - no statement differs in a way that is of no class, and each has its reading and its fold;
/// - every file asked of every tree is measured: 714 of a first part, 3,300 of a part inside an outer package, and 53 of the trees whose fourth root stands anywhere;
/// - linking gives each file asked of each tree what the model gives it.
#[test]
fn where_no_root_is_given_linking_differs_from_the_fold_as_the_table_counts_from_the_places() {
    let (beyond, unclassed, statements, apart) = measured(&["own-", "anywhere"]);

    assert_eq!(beyond, Vec::<String>::new());
    assert_eq!(unclassed, Vec::<String>::new());
    assert_eq!(statements, 714 + 3300 + 53);
    assert_eq!(apart, Vec::<String>::new());
}
