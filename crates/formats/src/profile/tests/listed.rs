// SPDX-License-Identifier: MIT OR Apache-2.0
//! A list of files: how many it counts, how many it names, and the order that it holds.

use crate::{Bounded, LISTED, Listed};

/// A list names its first 100 files and is truncated only when it counts more.
///
/// Scenario: lists are made of no path, of 100 paths and of 101 paths, numbered in order.
///
/// Expected behavior:
/// - the bound is 100;
/// - the list of none counts 0, names none and is not truncated;
/// - the list of 100 counts 100, names all 100 and is not truncated;
/// - the list of 101 counts 101, names the first 100, the last of them `f099.py`, and is truncated.
#[test]
fn a_list_names_its_first_100_files_and_is_truncated_only_when_it_counts_more() {
    let numbered: Vec<String> = (0..101).map(|number| format!("f{number:03}.py")).collect();

    let none = Listed::of(&[]);
    let full = Listed::of(&numbered[..100]);
    let over = Listed::of(&numbered);

    assert_eq!(LISTED, 100);
    assert_eq!(
        (none.total(), none.count(), none.truncated()),
        (0, 0, false)
    );
    assert_eq!(
        (full.total(), full.count(), full.truncated()),
        (100, 100, false)
    );
    assert_eq!(
        (over.total(), over.count(), over.truncated()),
        (101, 100, true)
    );
    assert_eq!(over.files(), &numbered[..100]);
    assert_eq!(over.files().last(), Some(&"f099.py".to_owned()));
}

/// A list holds its paths each once and in the order of the paths, whatever order they are given in, and writes its four fields in the page's order.
///
/// Scenario: a list is made of three paths given out of order, one of them twice, among them one that opens with a capital and one with a letter past ASCII; it is written as its value.
///
/// Expected behavior:
/// - it counts 3 files, the path given twice once, and names `Z.py`, `a/b.py` and `é.py`, in that order, which is the order of the paths by code point;
/// - its value is exactly `count`, `total`, `truncated` and `files`, as below.
#[test]
fn a_list_holds_its_paths_each_once_in_their_order_and_writes_its_fields_in_the_page_s_order() {
    let given = ["é.py", "a/b.py", "Z.py", "a/b.py"].map(str::to_owned);

    let listed = Listed::of(&given);

    assert_eq!((listed.total(), listed.count()), (3, 3));
    assert_eq!(listed.files(), ["Z.py", "a/b.py", "é.py"]);
    assert_eq!(
        listed.value().to_string(),
        r#"{"count":3,"total":3,"truncated":false,"files":["Z.py","a/b.py","é.py"]}"#
    );
}

/// A bounded list keeps its items in the order that it is given them, names the first 100, and counts every one, so that its maker's order is the one that it writes.
///
/// Scenario: bounded lists are made of the texts `z`, `a` and `m`, in that order, and of 101 texts numbered from 100 down to 0.
///
/// Expected behavior:
/// - the first names `z`, `a` and `m` in that order, counts 3 and is not truncated;
/// - the second counts 101, names its first 100, from `100` down to `1`, and is truncated.
#[test]
fn a_bounded_list_keeps_the_order_it_is_given_and_names_its_first_100() {
    let given = Bounded::of(vec!["z", "a", "m"]);
    let long = Bounded::of((0..=100).rev().map(|at| at.to_string()).collect());

    assert_eq!(
        (given.items(), given.total(), given.truncated()),
        (&["z", "a", "m"][..], 3, false)
    );
    let named: Vec<String> = (1..=100).rev().map(|at| at.to_string()).collect();
    assert_eq!(
        (long.items(), long.total(), long.truncated()),
        (&named[..], 101, true)
    );
}
