// SPDX-License-Identifier: MIT OR Apache-2.0
//! The classes of difference told by hand: what a reading gives against what a fold says that it must give, one difference at a time, and a difference that is of no class.

use super::super::{Class, Failing, Folded, Gives, Policy, differs, measure};
use super::{gives, recording};

/// Returns the fold that gives `gives`, the statement failing on `fails`
/// of two orders that count.
fn fold(gives: Gives, fails: Failing) -> Folded {
    Folded {
        gives,
        fails,
        allowed: 2,
        counted: 2,
    }
}

/// Returns the classes in which `reading` differs from `fold`, and how
/// many of its differences are of no class.
fn told(reading: &Gives, fold: &Folded) -> (Vec<Class>, usize) {
    let (classes, beyond) = differs(reading, fold);
    (classes.into_iter().collect(), beyond.len())
}

/// A reading that differs from the fold by its file's module name or by one edge differs in the class of that difference alone.
///
/// Scenario: A fold gives a file the module name `p.r`, a certain edge to `a/x.py` and a possible edge to `b/x.py`, the statement failing on no order. It is held to nine readings made by hand: the same; the same under the name `q.r`; the same under no name; one with no edge to `a/x.py`; one with no edge to `b/x.py`; one whose edge to `b/x.py` is certain; one with a certain edge more, to `c/x.py`; one with a possible edge more, to `c/x.py`; and one whose edge to `a/x.py` is possible.
///
/// Expected behavior:
/// - the reading that gives the same differs in no class;
/// - another module name, and no module name, are each the file's own module name;
/// - an edge of the fold that the reading does not give, certain or possible, is an edge missed;
/// - a certain edge where the fold's is possible is certain though some order does not give it;
/// - a certain edge that the fold does not give is certain though no order gives it;
/// - a possible edge that the fold does not give is possible though no order gives it;
/// - a possible edge where the fold's is certain is possible though every order gives it;
/// - none of them differs in a way that is of no class.
#[test]
fn a_reading_that_differs_by_its_name_or_by_one_edge_differs_in_that_class_alone() {
    let must = fold(gives("p.r", "a/x.py", "b/x.py", "", ""), Failing::OnNone);
    let reading = |module, certain, possible| gives(module, certain, possible, "", "");

    let same = told(&reading("p.r", "a/x.py", "b/x.py"), &must);
    let another_name = told(&reading("q.r", "a/x.py", "b/x.py"), &must);
    let no_name = told(&reading("", "a/x.py", "b/x.py"), &must);
    let certain_missed = told(&reading("p.r", "", "b/x.py"), &must);
    let possible_missed = told(&reading("p.r", "a/x.py", ""), &must);
    let certain_on_some = told(&reading("p.r", "a/x.py b/x.py", ""), &must);
    let certain_on_none = told(&reading("p.r", "a/x.py c/x.py", "b/x.py"), &must);
    let possible_on_none = told(&reading("p.r", "a/x.py", "b/x.py c/x.py"), &must);
    let possible_on_every = told(&reading("p.r", "", "a/x.py b/x.py"), &must);

    assert_eq!(same, (vec![], 0));
    assert_eq!(another_name, (vec![Class::OwnName], 0));
    assert_eq!(no_name, (vec![Class::OwnName], 0));
    assert_eq!(certain_missed, (vec![Class::Missed], 0));
    assert_eq!(possible_missed, (vec![Class::Missed], 0));
    assert_eq!(certain_on_some, (vec![Class::CertainOnSome], 0));
    assert_eq!(certain_on_none, (vec![Class::CertainOnNone], 0));
    assert_eq!(possible_on_none, (vec![Class::PossibleOnNone], 0));
    assert_eq!(possible_on_every, (vec![Class::PossibleOnEvery], 0));
}

/// A reading that differs from the fold by what a failing statement writes differs in one of three classes, and otherwise in a way that is of no class.
///
/// Scenario: Three folds are made by hand, of a statement that gives no edge: one that writes the missing import `p.x`, failing on every order; one that names the external package `p.x`, failing on every order; and one that writes nothing, failing on some orders and not on others. Each is held to readings made by hand: one that writes the missing import `p.x`, one that names the external package `p.x`, one that writes nothing, and, against the first fold, one that writes the missing import `p.y`.
///
/// Expected behavior:
/// - against the fold's missing import, the same missing import differs in nothing, nothing written is no missing import though every order fails closed, and the external package is one for a missing import;
/// - against the fold's external package, the same external package differs in nothing, and the missing import is one for an external package;
/// - against the fold that writes nothing, nothing written differs in nothing, and the missing import is one where some order finds the module;
/// - a missing import of another name, no external package where the fold names one, and an external package where the fold writes nothing, are each one difference of no class, and of no class at all.
#[test]
fn a_reading_that_differs_by_what_a_failing_statement_writes_is_of_three_classes_or_of_none() {
    let missing = fold(gives("u", "", "", "", "p.x"), Failing::OnEvery);
    let external = fold(gives("u", "", "", "p.x", ""), Failing::OnEvery);
    let neither = fold(gives("u", "", "", "", ""), Failing::OnSome);
    let writes = gives("u", "", "", "", "p.x");
    let names = gives("u", "", "", "p.x", "");
    let nothing = gives("u", "", "", "", "");
    let another = gives("u", "", "", "", "p.y");

    assert_eq!(told(&writes, &missing), (vec![], 0));
    assert_eq!(told(&nothing, &missing), (vec![Class::Unwritten], 0));
    assert_eq!(told(&names, &missing), (vec![Class::Swapped], 0));
    assert_eq!(told(&names, &external), (vec![], 0));
    assert_eq!(told(&writes, &external), (vec![Class::Swapped], 0));
    assert_eq!(told(&nothing, &neither), (vec![], 0));
    assert_eq!(
        told(&writes, &neither),
        (vec![Class::MissingThoughFound], 0)
    );
    assert_eq!(told(&another, &missing), (vec![], 1));
    assert_eq!(told(&nothing, &external), (vec![], 1));
    assert_eq!(told(&names, &neither), (vec![], 1));
}

/// A second difference in what a reading writes, beside one that a class names, is of no class.
///
/// Scenario: Four folds are made by hand, of a statement that gives no edge: one that writes nothing, failing on some orders and not on others; one that names the external package `p.x`, failing on every order; one that writes the missing import `p.x`, failing on every order; and one that writes the missing import `p.x` and names the external package `q` too, which no fold of recorded answers does. The first two are held to a reading that writes the missing import `p.x` and names the external package `q`; the third to a reading that names the external package `q` and writes the missing import `p.y`; and the fourth to a reading that writes nothing.
///
/// Expected behavior:
/// - against the fold that writes nothing, the missing import is one where some order finds the module, and the external package is one difference of no class;
/// - against the fold's external package, the missing import is one for an external package, and the external package of another name is one difference of no class;
/// - against the fold's missing import, the external package is one for a missing import, and the missing import of another name is one difference of no class;
/// - against the fold that writes a missing import and names an external package, nothing written is no missing import though every order fails closed, and the external package that the reading does not name is one difference of no class.
#[test]
fn a_second_difference_in_what_a_reading_writes_beside_one_that_a_class_names_is_of_no_class() {
    let neither = fold(gives("u", "", "", "", ""), Failing::OnSome);
    let external = fold(gives("u", "", "", "p.x", ""), Failing::OnEvery);
    let missing = fold(gives("u", "", "", "", "p.x"), Failing::OnEvery);
    let both = fold(gives("u", "", "", "q", "p.x"), Failing::OnEvery);
    let writes_and_names = gives("u", "", "", "q", "p.x");
    let names_and_writes_another = gives("u", "", "", "q", "p.y");
    let nothing = gives("u", "", "", "", "");

    assert_eq!(
        told(&writes_and_names, &neither),
        (vec![Class::MissingThoughFound], 1)
    );
    assert_eq!(
        told(&writes_and_names, &external),
        (vec![Class::Swapped], 1)
    );
    assert_eq!(
        told(&names_and_writes_another, &missing),
        (vec![Class::Swapped], 1)
    );
    assert_eq!(told(&nothing, &both), (vec![Class::Unwritten], 1));
}

/// A missing import written where every order finds the module is a missing import where some order finds it.
///
/// Scenario: A fold made by hand gives a certain edge to `a/p/x.py`, its statement failing on no order. It is held to a reading that gives the same edge and writes the missing import `p.x`.
///
/// Expected behavior:
/// - the reading differs as a missing import where some order finds the module, and in nothing that is of no class.
#[test]
fn a_missing_import_written_where_every_order_finds_the_module_is_one_though_found() {
    let found = fold(gives("u", "a/p/x.py", "", "", ""), Failing::OnNone);
    let reading = gives("u", "a/p/x.py", "", "", "p.x");

    assert_eq!(told(&reading, &found), (vec![Class::MissingThoughFound], 0));
}

/// A statement that has no reading is measured as of no class, and none is passed over.
///
/// Scenario: The recorded file of the trees made by hand is measured, with the own project first, against a reading that gives no file anything.
///
/// Expected behavior:
/// - every file asked of every tree is measured, 77 of them;
/// - each is said, in one line, to have no reading or no fold, and none differs in a class.
#[test]
fn a_statement_with_no_reading_is_measured_as_of_no_class() {
    let hand = recording("hand");

    let measured = measure(&hand, &Policy::OwnFirst, |_| {
        std::collections::BTreeMap::new()
    });

    assert_eq!(measured.statements, 77);
    assert_eq!(measured.unclassed.len(), 77);
    assert!(
        measured.unclassed[0].ends_with(": no reading, or no fold"),
        "{:?}",
        measured.unclassed[0]
    );
    assert_eq!(measured.differing, []);
}
