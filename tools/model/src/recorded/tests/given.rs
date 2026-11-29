// SPDX-License-Identifier: MIT OR Apache-2.0
//! The model's reading under given roots held to each recorded answer (2.40 of `docs/spec/graph.md`), and the judge held to find a file that Python did not load, a bound on whose answer nothing differs and a module name that Python does not give.

use std::collections::BTreeSet;

use super::super::{BOUNDS, Fails, Judged, Tree, expected, families, judge};
use super::{modelled, recording};

/// Returns how many statements the family `family` asks: for each of its
/// trees, one for each order of its roots and each file asked.
fn statements(family: &str) -> usize {
    let families = families();
    let (_, trees) = families.iter().find(|(name, _)| *name == family).unwrap();
    let asked = |tree: &Tree| tree.orders().len() * tree.asked.len();
    trees.iter().map(asked).sum()
}

/// Returns what holding the model's reading to the recorded file of
/// `family` finds.
fn held(family: &str) -> Judged {
    judge(&recording(family), modelled)
}

/// Under roots given in each order, the model reads each statement asked of a first part as Python answered it.
///
/// Scenario: The recorded file of the grid's trees of a first part is read: 34 trees, the part `p` held in each of three places as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing. For each tree and each of the six orders of its three places, the model reads the tree with its roots given in that order, and what it gives each file asked is held to Python's answer: seven statements from the top in a file of a fourth root, and `from . import x` in a file inside each folder and each package.
///
/// Expected behavior:
/// - no statement is at odds: the file's module name is the name that Python ran it as, or none; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of the family is judged: for each tree, six orders of each file asked.
#[test]
fn the_model_reads_each_statement_of_a_first_part_as_python_answered_on_each_order() {
    let judged = held("first");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("first"));
}

/// Under roots given in each order, the model reads each statement asked of a part inside an outer package whose name no `__init__.py` bear as Python answered it.
///
/// Scenario: The recorded file of the grid's trees of a part inside an outer package whose name no `__init__.py` bear is read: 35 trees, each place holding a folder `ns`, with an `__init__.py` that extends its path in none of the three places, and `sub` inside it as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the eight files asked, each of one statement from the top, is held to Python's answer.
///
/// Expected behavior:
/// - no statement is at odds: the file's module name is the name that Python ran it as; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of the family is judged: for each tree, six orders of eight files.
#[test]
fn the_model_reads_each_statement_of_a_part_inside_a_package_of_no_init_as_python_answered() {
    let judged = held("under-0");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("under-0"));
}

/// Under roots given in each order, the model reads each statement asked of a part inside an outer package whose name one `__init__.py` bears as Python answered it.
///
/// Scenario: The recorded file of the grid's trees of a part inside an outer package whose name one `__init__.py` bears is read: 75 trees, each place holding a folder `ns`, with an `__init__.py` that extends its path in one of the three places, and `sub` inside it as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the eight files asked, each of one statement from the top, is held to Python's answer.
///
/// Expected behavior:
/// - no statement is at odds: the file's module name is the name that Python ran it as; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of the family is judged: for each tree, six orders of eight files.
#[test]
fn the_model_reads_each_statement_of_a_part_inside_a_package_of_one_init_as_python_answered() {
    let judged = held("under-1");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("under-1"));
}

/// Under roots given in each order, the model reads each statement asked of a part inside an outer package whose name two `__init__.py` bear as Python answered it.
///
/// Scenario: The two recorded files of the grid's trees of a part inside an outer package whose name two `__init__.py` bear are read: 75 trees, each place holding a folder `ns`, with an `__init__.py` that extends its path in two of the three places, and `sub` inside it as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing; 45 in whose third place, the one with no `__init__.py`, `sub` is a package or a module, and 30 in which it is a folder or nothing. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the eight files asked, each of one statement from the top, is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the 45 trees is at odds, as the tests of the other families say it, and each is judged: for each tree, six orders of eight files;
/// - none of the 30 trees, and each is judged.
#[test]
fn the_model_reads_each_statement_of_a_part_inside_a_package_of_two_inits_as_python_answered() {
    for family in ["under-2-held", "under-2-bare"] {
        let judged = held(family);

        assert_eq!(judged.odds, Vec::<String>::new(), "{family}");
        assert_eq!(judged.judged, statements(family), "{family}");
    }
}

/// Under roots given in each order, the model reads each statement asked of a part inside an outer package whose name three `__init__.py` bear as Python answered it.
///
/// Scenario: The recorded file of the grid's trees of a part inside an outer package whose name three `__init__.py` bear is read: 35 trees, each place holding a folder `ns`, with an `__init__.py` that extends its path in three of the three places, and `sub` inside it as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the eight files asked, each of one statement from the top, is held to Python's answer.
///
/// Expected behavior:
/// - no statement is at odds: the file's module name is the name that Python ran it as; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of the family is judged: for each tree, six orders of eight files.
#[test]
fn the_model_reads_each_statement_of_a_part_inside_a_package_of_three_inits_as_python_answered() {
    let judged = held("under-3");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("under-3"));
}

/// Under roots given in each order, the model reads each statement of the trees made by hand as Python answered it, save where an entry of the list of bounds says why it differs.
///
/// Scenario: The recorded file of the trees made by hand is read: two roots of one project, a root that two projects give, a project inside a project, each level of a relative name, each form of statement, what an `__init__.py` makes, each place of an assignment to `__path__`, and a part that a namespace package lacks inside a regular package and at the top. For each tree and each order of its roots, the model reads the tree with its roots given in that order, and what it gives each file asked is held to Python's answer and to the list of bounds.
///
/// Expected behavior:
/// - no statement is at odds: each reads as Python answered, or differs as the bound that names it says, and no bound names a statement that reads as Python answered;
/// - every statement of the family is judged;
/// - every entry of the list of bounds is met by an answer of this family.
#[test]
fn the_model_reads_each_statement_of_the_trees_made_by_hand_as_python_answered_or_as_a_bound_says()
{
    let judged = held("hand");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("hand"));
    assert_eq!(judged.met, (0..BOUNDS.len()).collect::<BTreeSet<usize>>());
}

/// The judge finds a file that Python did not load, a module name that Python does not give, and an error that Python did not raise.
///
/// Scenario: The recorded file of the trees of a first part is changed in its first tree, in which each place holds `p` as a package that extends its path, on the order `a>b>c`, one way at a time: the answer of `import p.x` is given `c/p/x.py` as one more file loaded; the answer of `from . import x` in `a/p/r.py` is said to have run as `q.r`; and the answer of `import p` is said to have raised `ModuleNotFoundError` for `p`. The model's reading is held to each.
///
/// Expected behavior:
/// - the recorded file as committed puts no statement at odds;
/// - each change puts one statement at odds, the one changed, on that order.
#[test]
fn the_judge_finds_a_file_a_module_name_and_an_error_that_python_did_not_give() {
    let changed = |file: &str, change: &dyn Fn(&mut super::super::Answer)| {
        let mut recording = recording("first");
        let questions = &mut recording.trees[0].questions;
        let question = questions
            .iter_mut()
            .find(|question| question.file == file)
            .unwrap();
        change(&mut question.answers[0].1);
        judge(&recording, modelled).odds
    };

    let committed = held("first").odds;
    let loaded = changed("d/u2.py", &|answer| {
        answer.loaded.push(Some("c/p/x.py".to_owned()));
    });
    let named = changed("a/p/r.py", &|answer| {
        answer.module = Some("q.r".to_owned());
    });
    let raised = changed("d/u1.py", &|answer| {
        answer.fails = Some(Fails::NoModule("p".to_owned()));
    });

    assert_eq!(committed, Vec::<String>::new());
    for (odds, file) in [
        (loaded, "d/u2.py"),
        (named, "a/p/r.py"),
        (raised, "d/u1.py"),
    ] {
        assert_eq!(odds.len(), 1, "{odds:?}");
        assert!(
            odds[0].starts_with(&format!("first-EEE {file} on a>b>c: ")),
            "{odds:?}"
        );
    }
}

/// A bound on whose answer the reading does not differ, and a statement with no reading, are each at odds.
///
/// Scenario: The recorded file of the trees made by hand is held to two readings that are not the model's: one that gives each file asked exactly what Python's answer gives, so that nothing differs anywhere; and one that gives no file anything.
///
/// Expected behavior:
/// - the reading that never differs is at odds on as many statements as the model's reading differs on by a bound, and meets no bound;
/// - the reading that gives nothing is at odds on every statement.
#[test]
fn a_bound_on_whose_answer_nothing_differs_and_a_statement_with_no_reading_are_at_odds() {
    let hand = recording("hand");
    let as_python = |tree: &Tree, order: &[String]| {
        let recorded = hand
            .trees
            .iter()
            .find(|recorded| recorded.tree == *tree)
            .unwrap();
        let gives = recorded.questions.iter().map(|question| {
            let (_, answer) = question.answers.iter().find(|(of, _)| of == order).unwrap();
            (
                question.file.clone(),
                expected(tree, &question.file, answer),
            )
        });
        gives.collect()
    };

    let never = judge(&hand, as_python);
    let nothing = judge(&hand, |_, _| std::collections::BTreeMap::new());

    let bounded = hand.trees.iter().flat_map(|recorded| {
        let tree = &recorded.tree;
        let orders = tree.orders().into_iter().map(|order| tree.spelled(&order));
        let named = move |order: String| {
            let files = tree.asked.iter();
            files.filter(move |file| super::super::bound(&tree.name, file, &order).is_some())
        };
        orders.flat_map(named).collect::<Vec<_>>()
    });
    assert_eq!(never.odds.len(), bounded.count());
    assert_eq!(never.met, BTreeSet::new());
    assert_eq!(nothing.odds.len(), statements("hand"));
}
