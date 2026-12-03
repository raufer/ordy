// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a comparison of decisions reads, and what it does not: the store against itself, and the fields and orders that 10.7 of the page leaves uncompared, each equal, exit `0`.

use serde_json::json;

use super::given::{changed, compared, equal, oracle, outcome, records, store};

/// The store compared with itself is equal, and a decision that the records alone make changes no outcome.
///
/// Scenario: the members are two runs: the store on both sides; the store on the oracle's side, and the store with a decision of `b9 c9` beside it on the records'.
///
/// Expected behavior:
/// - the first prints that 4 decisions were compared, each equal, with 3 of the oracle's tests compared;
/// - the second prints the same, with 1 of the records' decisions standing alone;
/// - each exits `0`.
#[test]
fn the_store_against_itself_is_equal_and_a_decision_of_the_records_alone_changes_nothing() {
    let mut more = store();
    more.push(json!({"format_version": 0, "producer": "ordy 0.1.0", "base": "b9", "commit": "c9", "changed": [], "decision": "narrowed", "tests": []}));

    let itself = compared(&oracle(&store()), &records(&store()), None);
    let beside = compared(&oracle(&store()), &records(&more), None);

    assert_eq!((itself.out, itself.exit), (vec![equal()], 0));
    assert_eq!(
        (beside.out, beside.exit),
        (vec![outcome("equal", 4, [4, 0, 0], [0, 1], 3)], 0)
    );
}

/// What a comparison does not read changes no outcome: a producer, a test's or a reason's words, and an order.
///
/// Scenario: the members are three runs, each against the store: the records' `b2 c2` is written by another producer and owes its two tests by `stage`, each saying other words; the records' `b1 c1` decides everything for the reason `unrecorded`, in other words; the records' `b2 c2` lists its changed paths and its tests in the other order.
///
/// Expected behavior:
/// - each prints that 4 decisions were compared, each equal;
/// - each exits `0`.
#[test]
fn what_a_comparison_does_not_read_changes_no_outcome() {
    let words = changed(1, |decision| {
        decision["producer"] = json!("ordy 0.1.0");
        for test in decision["tests"].as_array_mut().unwrap() {
            test["by"] = json!("stage");
            test["says"] = json!("Other words.");
        }
    });
    let reasons = changed(0, |decision| {
        decision["reasons"] = json!([{"by": "unrecorded", "says": "No recording was given."}]);
    });
    let order = changed(1, |decision| {
        decision["changed"].as_array_mut().unwrap().reverse();
        decision["tests"].as_array_mut().unwrap().reverse();
    });

    for (member, records) in [words, reasons, order].iter().enumerate() {
        let ran = compared(&oracle(&store()), &self::records(records), None);
        assert_eq!((ran.out, ran.exit), (vec![equal()], 0), "member {member}");
    }
}
