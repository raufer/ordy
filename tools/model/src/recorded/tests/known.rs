// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of known differences, which is linking's: its check held to name a count that rises and an entry that is stale, and the measure held to say what is of no class. The model's own reading has no entry: `exact.rs` holds it equal to the fold.

use std::collections::BTreeSet;

use super::super::{Class, Differing, Measured, Policy, Tree, measure, outside};
use super::{modelled_by_projects, recording};

/// An external package of another name, added to a reading of a recorded statement, is of no class.
///
/// Scenario: The recorded file of the trees of two `__init__.py` whose third place holds `sub` is measured, with the own project first, against the model's reading with one thing added: the two statements `d/u3.py` of `under-iM.i0.oE` and `d/u4.py` of `under-iM.iF.oE` each name the external package `other.name` too.
///
/// Expected behavior:
/// - each of the two statements, and no other, is said in one line to differ in a way that is of no class;
/// - no statement of the file differs in a class.
#[test]
fn an_external_package_of_another_name_added_to_a_reading_is_of_no_class() {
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
    assert_eq!(measured.differing, []);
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
