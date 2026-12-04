// SPDX-License-Identifier: MIT OR Apache-2.0
//! The planted faults where the records say less than the oracle, or read another change: each unexplained, exit `1`, whatever the explanations say, and an explanation that names one is a difference too.

use serde_json::{Value, json};

use super::given::{changed, compared, one_unexplained, oracle, outcome, records, store};

/// Returns an explanation of `test` at the decision of `base` and `commit`, or of the decision as a whole for no test.
fn at(base: &str, commit: &str, test: Option<&str>) -> Value {
    let mut explanation = json!({"base": base, "commit": commit, "reason": "A planted lack."});
    if let Some(test) = test {
        explanation["test"] = json!(test);
    }
    explanation
}

/// Records that read another change are unexplained there, and so is an explanation of that decision.
///
/// Scenario: the records' `b2 c2` names `shop/z.py` among its changed paths beside the oracle's two, and owes the same tests; the run is made with no explanation, then with one of the decision `b2 c2` as a whole.
///
/// Expected behavior:
/// - the first says that at `b2 c2` the records' `changed` is not the oracle's, then that 3 decisions are equal and 1 unexplained;
/// - the second says the same, then that the explanation of the decision names where the records select less, then the same last line;
/// - both exit `1`.
#[test]
fn records_that_read_another_change_are_unexplained_there_and_so_is_its_explanation() {
    let records = self::records(&changed(1, |decision| {
        decision["changed"]
            .as_array_mut()
            .unwrap()
            .push(json!("shop/z.py"));
    }));
    let other = "unexplained: b2 c2: the records' `changed` is not the oracle's, so the two sides decided other changes.";

    let alone = compared(&oracle(&store()), &records, None);
    let named = compared(&oracle(&store()), &records, Some(&[at("b2", "c2", None)]));

    assert_eq!(alone.out, [other.to_owned(), one_unexplained()]);
    assert_eq!(
        named.out,
        [
            other.to_owned(),
            "unexplained: the explanation of the decision b2 c2 names where the records select less than the oracle, which no explanation covers.".to_owned(),
            one_unexplained()
        ]
    );
    assert_eq!((alone.exit, named.exit), (1, 1));
}

/// A test that the records lack is unexplained, and so is an explanation that names it, at its decision or at every decision.
///
/// Scenario: the records' `b2 c2` lacks `tests/test_a.py`; the run is made with no explanation, then with one of that test at `b2 c2`, then with one of that test at every decision.
///
/// Expected behavior:
/// - the first says that the oracle owes `tests/test_a.py` at `b2 c2` and the records do not, then that 1 decision is unexplained;
/// - the second says the same, then that the explanation of the test at `b2 c2` names where the records select less, then the same last line;
/// - the third says the same of the explanation of the test at every decision;
/// - all three exit `1`.
#[test]
fn a_test_that_the_records_lack_is_unexplained_and_so_is_its_explanation() {
    let records = self::records(&changed(1, |decision| {
        decision["tests"].as_array_mut().unwrap().remove(0);
    }));
    let lacks =
        "unexplained: b2 c2: the oracle owes the test `tests/test_a.py`, and the records do not.";

    let alone = compared(&oracle(&store()), &records, None);
    let named = compared(
        &oracle(&store()),
        &records,
        Some(&[at("b2", "c2", Some("tests/test_a.py"))]),
    );
    let every = compared(
        &oracle(&store()),
        &records,
        Some(&[json!({"test": "tests/test_a.py", "reason": "A planted lack."})]),
    );

    assert_eq!(alone.out, [lacks.to_owned(), one_unexplained()]);
    assert_eq!(
        named.out,
        [
            lacks.to_owned(),
            "unexplained: the explanation of the test `tests/test_a.py` at b2 c2 names where the records select less than the oracle, which no explanation covers.".to_owned(),
            one_unexplained()
        ]
    );
    assert_eq!(
        every.out,
        [
            lacks.to_owned(),
            "unexplained: the explanation of the test `tests/test_a.py` at every decision names where the records select less than the oracle, which no explanation covers.".to_owned(),
            one_unexplained()
        ]
    );
    assert_eq!((alone.exit, named.exit, every.exit), (1, 1, 1));
}

/// An explanation of a test at every decision that covers an extra at one decision and names a lack at another is a difference all the same.
///
/// Scenario: the records' `b2 c2` lacks `tests/test_a.py` and their `b3 c3` owes it beside `tests/test_c.py`; one explanation names `tests/test_a.py` at every decision.
///
/// Expected behavior:
/// - standard output says that the oracle owes `tests/test_a.py` at `b2 c2` and the records do not, then that the explanation of the test at every decision names where the records select less, then that the extra at `b3 c3` is explained by it, then that 2 decisions are equal, 1 an explained superset and 1 unexplained;
/// - the exit is `1`.
#[test]
fn an_explanation_that_covers_an_extra_and_names_a_lack_is_a_difference() {
    let mut planted = store();
    planted[1]["tests"].as_array_mut().unwrap().remove(0);
    planted[2]["tests"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path": "tests/test_a.py", "by": "stage", "says": "A stage adds it."}));

    let ran = compared(
        &oracle(&store()),
        &records(&planted),
        Some(&[json!({"test": "tests/test_a.py", "reason": "A planted lack."})]),
    );

    assert_eq!(
        ran.out,
        [
            "unexplained: b2 c2: the oracle owes the test `tests/test_a.py`, and the records do not.".to_owned(),
            "unexplained: the explanation of the test `tests/test_a.py` at every decision names where the records select less than the oracle, which no explanation covers.".to_owned(),
            "explained: b3 c3 `tests/test_a.py`: A planted lack.".to_owned(),
            outcome("unexplained", 4, [2, 1, 1], [0, 0], 3)
        ]
    );
    assert_eq!(ran.exit, 1);
}

/// A decision of the oracle's that no record answers is unexplained, and counted as the oracle's alone.
///
/// Scenario: the records hold the store without `b3 c3`; the run is made with no explanation, then with one of the decision `b3 c3` as a whole.
///
/// Expected behavior:
/// - the first says that the oracle decides `b3 c3` and no record does, then that 3 decisions were compared, each equal, with 1 of the oracle's standing alone and 2 of its tests compared;
/// - the second says the same, then that the explanation of the decision names where the records select less, then the same last line;
/// - both exit `1`.
#[test]
fn a_decision_that_no_record_answers_is_unexplained() {
    let mut records = store();
    records.remove(2);
    let missing = "unexplained: b3 c3: the oracle decides the change, and no record does.";
    let last = outcome("unexplained", 3, [3, 0, 0], [1, 0], 2);

    let alone = compared(&oracle(&store()), &self::records(&records), None);
    let named = compared(
        &oracle(&store()),
        &self::records(&records),
        Some(&[at("b3", "c3", None)]),
    );

    assert_eq!(alone.out, [missing.to_owned(), last.clone()]);
    assert_eq!(
        named.out,
        [
            missing.to_owned(),
            "unexplained: the explanation of the decision b3 c3 names where the records select less than the oracle, which no explanation covers.".to_owned(),
            last
        ]
    );
    assert_eq!((alone.exit, named.exit), (1, 1));
}

/// Records that narrow within the oracle's tests are unexplained, never read as a superset.
///
/// Scenario: the oracle's `b3 c3` owes `tests/test_z.py` beside `tests/test_c.py`; the records owe `tests/test_c.py` alone, as the store does.
///
/// Expected behavior:
/// - standard output says that the oracle owes `tests/test_z.py` at `b3 c3` and the records do not, then that 1 decision is unexplained, with 4 of the oracle's tests compared;
/// - the exit is `1`.
#[test]
fn records_within_the_oracle_s_tests_are_unexplained() {
    let wider = changed(2, |decision| {
        decision["tests"].as_array_mut().unwrap().push(
            json!({"path": "tests/test_z.py", "by": "reached", "says": "It may reach `shop/c.py`."}),
        );
    });

    let ran = compared(&oracle(&wider), &records(&store()), None);

    assert_eq!(
        ran.out,
        [
            "unexplained: b3 c3: the oracle owes the test `tests/test_z.py`, and the records do not.".to_owned(),
            outcome("unexplained", 4, [3, 0, 1], [0, 0], 4)
        ]
    );
    assert_eq!(ran.exit, 1);
}

/// Records that narrow where the oracle decides everything are unexplained, and so is an explanation of that decision.
///
/// Scenario: the records' `b1 c1` narrows to no test; the run is made with no explanation, then with one of the decision `b1 c1` as a whole.
///
/// Expected behavior:
/// - the first says that the oracle decides everything at `b1 c1` and the records narrow, then that 1 decision is unexplained;
/// - the second says the same, then that the explanation of the decision names where the records select less, then the same last line;
/// - both exit `1`.
#[test]
fn records_that_narrow_where_the_oracle_decides_everything_are_unexplained() {
    let records = self::records(&changed(0, |decision| {
        let object = decision.as_object_mut().unwrap();
        object.remove("grounds");
        object.insert("decision".to_owned(), json!("narrowed"));
        object.insert("tests".to_owned(), json!([]));
    }));
    let narrowed = "unexplained: b1 c1: the oracle decides everything, and the records narrow.";

    let alone = compared(&oracle(&store()), &records, None);
    let named = compared(&oracle(&store()), &records, Some(&[at("b1", "c1", None)]));

    assert_eq!(alone.out, [narrowed.to_owned(), one_unexplained()]);
    assert_eq!(
        named.out,
        [
            narrowed.to_owned(),
            "unexplained: the explanation of the decision b1 c1 names where the records select less than the oracle, which no explanation covers.".to_owned(),
            one_unexplained()
        ]
    );
    assert_eq!((alone.exit, named.exit), (1, 1));
}
