// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking where no root is given, held equal to the fold of Python's recorded answers with the own project first, statement by statement, on every recorded file, and to the reference model's own reading of each tree.

use std::collections::{BTreeMap, BTreeSet};

use model::recorded::{Gives, Policy, Tree, folded};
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

/// Returns, over the families whose name opens with one of `openings`:
/// each statement on which linking with no root given does not give
/// what the fold with the own project first says that a reading must
/// give, said in one line, a statement that has no reading or no fold
/// among them; how many statements were compared; and the name of each
/// tree that linking reads otherwise than the model does.
fn compared(openings: &[&str]) -> (Vec<String>, usize, Vec<String>) {
    let (mut apart, mut statements, mut otherwise) = (Vec::new(), 0_usize, Vec::new());
    let names = FILES.iter().map(|(name, _)| *name);
    let opens = |name: &&str| openings.iter().any(|opening| name.starts_with(opening));
    for family in names.filter(opens) {
        for recorded in &recording(family).trees {
            let tree = &recorded.tree;
            let gives = linked_by_projects(tree);
            for file in &tree.asked {
                statements += 1;
                let fold = folded(recorded, file, &Policy::OwnFirst).map(|fold| fold.gives);
                let reading = gives.get(file);
                if fold.is_none() || fold.as_ref() != reading {
                    apart.push(format!(
                        "{family} {} {file}: the fold gives {fold:?}, and linking {reading:?}",
                        tree.name
                    ));
                }
            }
            if gives != modelled_by_projects(tree) {
                otherwise.push(tree.name.clone());
            }
        }
    }
    (apart, statements, otherwise)
}

/// Where no root is given, linking reads each recorded statement asked from a fourth root, and each of the trees made by hand, exactly as the fold of Python's answers says, and as the model reads it.
///
/// Scenario: The recorded files of the reference model's `tests/python/` whose trees are asked from a fourth root or made by hand are read. Each tree is given to `link` with no root given, each of its projects rooted as the tree's description says, and what the frozen graph gives each file asked, its module name, its certain and its possible edges, its external packages and its missing imports, is compared with the fold of that file's recorded answers over the orders that are allowed with its own project first, and with what the reference model reads of the same tree.
///
/// Expected behavior:
/// - linking gives each file asked exactly what the fold gives it, and each has its reading and its fold;
/// - every file asked of every tree is compared, 2,145 of them;
/// - linking gives each file asked of each tree what the model gives it.
#[test]
fn where_no_root_is_given_linking_reads_as_the_fold_says_from_a_fourth_root() {
    let (apart, statements, otherwise) = compared(&["first", "under-", "hand"]);

    assert_eq!(apart, Vec::<String>::new());
    assert_eq!(statements, 301 + 1760 + 84);
    assert_eq!(otherwise, Vec::<String>::new());
}

/// Where no root is given, linking reads each recorded statement asked from the places, and each of the trees whose fourth root stands anywhere, exactly as the fold of Python's answers says, and as the model reads it.
///
/// Scenario: The recorded files of the reference model's `tests/python/` whose trees are asked from the places, or have their fourth root in every place of an order, are read. Each tree is given to `link` with no root given, each root a project of its own, and what the frozen graph gives each file asked is compared with the fold of that file's recorded answers over the orders that are allowed with its own project first, and with what the reference model reads of the same tree.
///
/// Expected behavior:
/// - linking gives each file asked exactly what the fold gives it, and each has its reading and its fold;
/// - every file asked of every tree is compared: 714 of a first part, 3,300 of a part inside an outer package, and 53 of the trees whose fourth root stands anywhere;
/// - linking gives each file asked of each tree what the model gives it.
#[test]
fn where_no_root_is_given_linking_reads_as_the_fold_says_from_the_places() {
    let (apart, statements, otherwise) = compared(&["own-", "anywhere"]);

    assert_eq!(apart, Vec::<String>::new());
    assert_eq!(statements, 714 + 3300 + 53);
    assert_eq!(otherwise, Vec::<String>::new());
}
