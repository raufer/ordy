// SPDX-License-Identifier: MIT OR Apache-2.0
//! The model's reading where no root is given, measured against the fold with the own project first on every recorded file and held to the table of known differences; and the table's check held to name a count that rises and an entry that is stale.

use std::collections::BTreeSet;

use super::super::{Class, Differing, KNOWN, Measured, Policy, Tree, families, measure, outside};
use super::{modelled_by_projects, recording};

/// Returns what measuring the model's reading against the fold of the
/// recorded file of `family`, with the own project first, finds.
fn measured(family: &str) -> Measured {
    measure(&recording(family), &Policy::OwnFirst, modelled_by_projects)
}

/// Returns, over the families whose name opens with one of `openings`:
/// each line of what is outside the table; each statement that differs
/// in a way of no class; and how many statements were measured.
fn held(openings: &[&str]) -> (Vec<String>, Vec<String>, usize) {
    let (mut beyond, mut unclassed, mut statements) = (Vec::new(), Vec::new(), 0);
    let names = families().into_iter().map(|(name, _)| name);
    for family in names.filter(|name| openings.iter().any(|opening| name.starts_with(opening))) {
        let measured = measured(family);
        beyond.extend(outside(KNOWN, family, &measured));
        unclassed.extend(measured.unclassed);
        statements += measured.statements;
    }
    (beyond, unclassed, statements)
}

/// Where no root is given, the model reads each statement asked from a fourth root, and each of the trees made by hand, as the fold says, or differs from it as the table of known differences counts.
///
/// Scenario: The seven recorded files whose trees are asked from a fourth root or made by hand are read. Each tree is read by the model with no root given, each of its projects rooted as the tree's description says, and what the model gives each file asked is measured against the fold of that file's recorded answers over the orders that are allowed with its own project first.
///
/// Expected behavior:
/// - nothing is outside the table: in each class and each file, as many statements differ as the table counts, no more and no fewer;
/// - no statement differs in a way that is of no class, and each has its reading and its fold;
/// - every file asked of every tree is measured, 2,138 of them.
#[test]
fn where_no_root_is_given_the_model_differs_from_the_fold_as_the_table_counts_from_a_fourth_root() {
    let (beyond, unclassed, statements) = held(&["first", "under-", "hand"]);

    assert_eq!(beyond, Vec::<String>::new());
    assert_eq!(unclassed, Vec::<String>::new());
    assert_eq!(statements, 301 + 1760 + 77);
}

/// Where no root is given, the model reads each statement asked from the places, and each of the trees whose fourth root stands anywhere, as the fold says, or differs from it as the table of known differences counts.
///
/// Scenario: The eleven recorded files whose trees are asked from the places, or have their fourth root in every place of an order, are read. Each tree is read by the model with no root given, each root a project of its own, and what the model gives each file asked is measured against the fold of that file's recorded answers over the orders that are allowed with its own project first.
///
/// Expected behavior:
/// - nothing is outside the table: in each class and each file, as many statements differ as the table counts, no more and no fewer;
/// - no statement differs in a way that is of no class, and each has its reading and its fold;
/// - every file asked of every tree is measured: 714 of a first part, 3,300 of a part inside an outer package, and 53 of the trees whose fourth root stands anywhere.
#[test]
fn where_no_root_is_given_the_model_differs_from_the_fold_as_the_table_counts_from_the_places() {
    let (beyond, unclassed, statements) = held(&["own-", "anywhere"]);

    assert_eq!(beyond, Vec::<String>::new());
    assert_eq!(unclassed, Vec::<String>::new());
    assert_eq!(statements, 714 + 3300 + 53);
}

/// The statement that each class names differs in that class.
///
/// Scenario: For each of the nine classes of difference, the recorded file, the tree and the file asked that the class names as one small statement that differs so are taken, and the model's reading of that recorded file, with no root given, is measured against the fold with the own project first.
///
/// Expected behavior:
/// - the model's reading of the statement that each class names differs from the fold, and in that class.
#[test]
fn the_statement_that_each_class_names_differs_in_that_class() {
    for class in Class::ALL {
        let (family, tree, file) = class.shown();
        let differing = measured(family).differing;
        let named = differing
            .iter()
            .find(|one| one.tree == tree && one.file == file);

        assert!(
            named.is_some_and(|one| one.classes.contains(&class)),
            "{class:?}: {named:?}"
        );
    }
}

/// An external package of another name, added to the model's reading of a recorded statement that writes a missing import, is of no class.
///
/// Scenario: The recorded file of the trees of two `__init__.py` whose third place holds `sub` is measured, with the own project first, against the model's reading with one thing added: the two statements `d/u3.py` of `under-iM.i0.oE`, whose missing import stands for an external package, and `d/u4.py` of `under-iM.iF.oE`, whose missing import is written where some order finds the module, each name the external package `other.name` too.
///
/// Expected behavior:
/// - each of the two statements, and no other, is said in one line to differ in a way that is of no class;
/// - the first still differs as an external package for a missing import or the reverse, and the second as a missing import where some order finds the module;
/// - nothing is outside the table, the two classes counting what they counted.
#[test]
fn an_external_package_of_another_name_added_to_a_recorded_reading_is_of_no_class() {
    let named = [("under-iM.i0.oE", "d/u3.py"), ("under-iM.iF.oE", "d/u4.py")];
    let read = |tree: &Tree| {
        let mut gives = modelled_by_projects(tree);
        for (_, file) in named.iter().filter(|(of, _)| *of == tree.name) {
            let reading = gives.get_mut(*file).unwrap();
            reading.external.insert("other.name".to_owned());
        }
        gives
    };

    let measured = measure(&recording("under-2-held"), &Policy::OwnFirst, read);

    let said = |line: &String| line.split_once(": ").map(|(at, _)| at.to_owned());
    let unclassed: BTreeSet<String> = measured.unclassed.iter().filter_map(said).collect();
    assert_eq!(measured.unclassed.len(), 2);
    assert_eq!(
        unclassed,
        BTreeSet::from(named.map(|(tree, file)| format!("{tree} {file}")))
    );
    let differs_in = |(tree, file): (&str, &str), class| {
        let differing = measured.differing.iter();
        let mut at = differing.filter(|one| one.tree == tree && one.file == file);
        at.any(|one| one.classes.contains(&class))
    };
    assert!(differs_in(named[0], Class::Swapped));
    assert!(differs_in(named[1], Class::MissingThoughFound));
    assert_eq!(
        outside(KNOWN, "under-2-held", &measured),
        Vec::<String>::new()
    );
}

/// A count that rises above a table's and an entry that a reading no longer reaches are each outside the table.
///
/// Scenario: A table made by hand counts, of one file, two statements in which an edge is missed and one in which an external package stands for a missing import. What a measure found of that file is made by hand four times: two statements that miss an edge and a third with the external package, as the table counts; then a fourth statement that misses an edge too; then the first of the two taken out; and then, with the table's own counts, one statement more that differs by its file's module name, a class that the table does not name. The first is also held to the table as another file's, which the table does not name.
///
/// Expected behavior:
/// - what the table counts is inside it;
/// - one statement more in a class is outside it: the count rises, said by the file, the class and both counts;
/// - one statement fewer is outside it: the entry is stale;
/// - a statement in a class that the table does not name is a count that rises from none;
/// - for a file that the table does not name, each class in which a statement differs rises from none.
#[test]
fn a_count_that_rises_and_an_entry_that_is_stale_are_outside_the_table() {
    let table: &[(Class, &[(&str, usize)])] = &[
        (Class::Missed, &[("one", 2)]),
        (Class::Swapped, &[("one", 1)]),
    ];
    let differing = |file: &str, class: Class| Differing {
        tree: "by-hand".to_owned(),
        file: file.to_owned(),
        classes: BTreeSet::from([class]),
    };
    let found = |differing: Vec<Differing>| Measured {
        statements: 9,
        differing,
        unclassed: Vec::new(),
    };
    let as_counted = vec![
        differing("d/u1.py", Class::Missed),
        differing("d/u2.py", Class::Missed),
        differing("d/u3.py", Class::Swapped),
    ];
    let with = |more: Differing| [as_counted.clone(), vec![more]].concat();

    let inside = outside(table, "one", &found(as_counted.clone()));
    let more = outside(
        table,
        "one",
        &found(with(differing("d/u4.py", Class::Missed))),
    );
    let fewer = outside(table, "one", &found(as_counted[1..].to_vec()));
    let unnamed = outside(
        table,
        "one",
        &found(with(differing("d/u5.py", Class::OwnName))),
    );
    let another = outside(table, "two", &found(as_counted.clone()));

    assert_eq!(inside, Vec::<String>::new());
    assert_eq!(
        more,
        ["one, Missed: the reading differs in 3 and the table counts 2: the count rises"]
    );
    assert_eq!(
        fewer,
        ["one, Missed: the reading differs in 1 and the table counts 2: the entry is stale"]
    );
    assert_eq!(
        unnamed,
        ["one, OwnName: the reading differs in 1 and the table counts 0: the count rises"]
    );
    assert_eq!(
        another,
        [
            "two, Missed: the reading differs in 2 and the table counts 0: the count rises",
            "two, Swapped: the reading differs in 1 and the table counts 0: the count rises",
        ]
    );
}
