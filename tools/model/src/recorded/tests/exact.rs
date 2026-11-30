// SPDX-License-Identifier: MIT OR Apache-2.0
//! The model's reading where no root is given, held equal to the fold of Python's recorded answers with the own project first, statement by statement, on every recorded file.

use super::super::{Policy, families, folded};
use super::{modelled_by_projects, recording};

/// Returns, over the families whose name opens with one of `openings`:
/// each statement on which the model's reading with no root given is not
/// what the fold with the own project first says that a reading must
/// give, said in one line, a statement that has no reading or no fold
/// among them; and how many statements were compared.
fn compared(openings: &[&str]) -> (Vec<String>, usize) {
    let (mut apart, mut statements) = (Vec::new(), 0);
    let names = families().into_iter().map(|(name, _)| name);
    for family in names.filter(|name| openings.iter().any(|opening| name.starts_with(opening))) {
        for recorded in &recording(family).trees {
            let tree = &recorded.tree;
            let gives = modelled_by_projects(tree);
            for file in &tree.asked {
                statements += 1;
                let fold = folded(recorded, file, &Policy::OwnFirst).map(|fold| fold.gives);
                let reading = gives.get(file);
                if fold.is_none() || fold.as_ref() != reading {
                    apart.push(format!(
                        "{family} {} {file}: the fold gives {fold:?}, and the model {reading:?}",
                        tree.name
                    ));
                }
            }
        }
    }
    (apart, statements)
}

/// Where no root is given, the model reads each statement asked from a fourth root, and each of the trees made by hand, exactly as the fold of Python's answers says.
///
/// Scenario: The recorded files whose trees are asked from a fourth root or made by hand are read. Each tree is read by the model with no root given, each of its projects rooted as the tree's description says, and what the model gives each file asked, its module name, its certain and its possible edges, its external packages and its missing imports, is compared with the fold of that file's recorded answers over the orders that are allowed with its own project first.
///
/// Expected behavior:
/// - the model gives each file asked exactly what the fold gives it, and each has its reading and its fold;
/// - every file asked of every tree is compared, 2,138 of them.
#[test]
fn where_no_root_is_given_the_model_reads_as_the_fold_says_from_a_fourth_root() {
    let (apart, statements) = compared(&["first", "under-", "hand"]);

    assert_eq!(apart, Vec::<String>::new());
    assert_eq!(statements, 301 + 1760 + 77);
}

/// Where no root is given, the model reads each statement asked from the places, and each of the trees whose fourth root stands anywhere, exactly as the fold of Python's answers says.
///
/// Scenario: The recorded files whose trees are asked from the places, or have their fourth root in every place of an order, are read. Each tree is read by the model with no root given, each root a project of its own, and what the model gives each file asked is compared with the fold of that file's recorded answers over the orders that are allowed with its own project first.
///
/// Expected behavior:
/// - the model gives each file asked exactly what the fold gives it, and each has its reading and its fold;
/// - every file asked of every tree is compared: 714 of a first part, 3,300 of a part inside an outer package, and 53 of the trees whose fourth root stands anywhere.
#[test]
fn where_no_root_is_given_the_model_reads_as_the_fold_says_from_the_places() {
    let (apart, statements) = compared(&["own-", "anywhere"]);

    assert_eq!(apart, Vec::<String>::new());
    assert_eq!(statements, 714 + 3300 + 53);
}
