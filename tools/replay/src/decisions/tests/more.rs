// SPDX-License-Identifier: MIT OR Apache-2.0
//! The planted faults where the records select more than the oracle: each extra unexplained, exit `1`, unless an explanation covers it, an explained superset, exit `0`.

use serde_json::{Value, json};

use super::given::{changed, compared, one_unexplained, oracle, outcome, records, store};

/// Returns the store whose `b3 c3` also owes `tests/test_d.py`, as the records' side.
fn added() -> String {
    records(&changed(2, |decision| {
        decision["tests"]
            .as_array_mut()
            .unwrap()
            .push(json!({"path": "tests/test_d.py", "by": "stage", "says": "A stage adds it."}));
    }))
}

/// Returns the store whose `b2 c2` decides everything, as the records' side.
fn widened() -> String {
    records(&changed(1, |decision| {
        let object = decision.as_object_mut().unwrap();
        object.remove("tests");
        object.insert("decision".to_owned(), json!("everything"));
        object.insert(
            "grounds".to_owned(),
            json!([{"by": "ceiling", "says": "Too many tests."}]),
        );
    }))
}

/// The line of the extra `tests/test_d.py` at `b3 c3`, unexplained.
const EXTRA: &str =
    "unexplained: b3 c3: the records owe the test `tests/test_d.py`, and the oracle does not.";

/// The last line where one of the 4 decisions is an explained superset and the 3 others equal.
fn superset() -> String {
    outcome("explained superset", 4, [3, 1, 0], [0, 0], 3)
}

/// An extra that an explanation covers is an explained superset, exit `0`.
///
/// Scenario: the members are three runs: `tests/test_d.py` added at `b3 c3`, explained at that decision; the same, explained at every decision; `b2 c2` decided everything by the records, explained by that decision alone.
///
/// Expected behavior:
/// - the first two print that `tests/test_d.py` at `b3 c3` is explained, with the reason given, then that 3 decisions are equal and 1 an explained superset;
/// - the third prints that everything at `b2 c2` is explained, with its reason, then the same last line;
/// - each exits `0`.
#[test]
fn an_extra_that_an_explanation_covers_is_an_explained_superset() {
    let runs = [
        (
            compared(
                &oracle(&store()),
                &added(),
                Some(&[
                    json!({"base": "b3", "commit": "c3", "test": "tests/test_d.py", "reason": "A planted extra."}),
                ]),
            ),
            "explained: b3 c3 `tests/test_d.py`: A planted extra.",
        ),
        (
            compared(
                &oracle(&store()),
                &added(),
                Some(&[json!({"test": "tests/test_d.py", "reason": "A planted extra."})]),
            ),
            "explained: b3 c3 `tests/test_d.py`: A planted extra.",
        ),
        (
            compared(
                &oracle(&store()),
                &widened(),
                Some(&[json!({"base": "b2", "commit": "c2", "reason": "A planted widening."})]),
            ),
            "explained: b2 c2 everything: A planted widening.",
        ),
    ];

    for (ran, line) in runs {
        assert_eq!(
            (ran.out, ran.exit),
            (vec![line.to_owned(), superset()], 0),
            "{line}"
        );
    }
}

/// An extra that no explanation covers is unexplained.
///
/// Scenario: the members are two runs with no explanation: `tests/test_d.py` added at `b3 c3`; `b2 c2` decided everything by the records.
///
/// Expected behavior:
/// - the first says that the records owe `tests/test_d.py` at `b3 c3` and the oracle does not, the second that the records decide everything at `b2 c2` and the oracle narrows;
/// - each then says that 1 decision is unexplained, and exits `1`.
#[test]
fn an_extra_that_no_explanation_covers_is_unexplained() {
    let runs = [
        (compared(&oracle(&store()), &added(), None), EXTRA),
        (
            compared(&oracle(&store()), &widened(), None),
            "unexplained: b2 c2: the records decide everything, and the oracle narrows.",
        ),
    ];

    for (ran, line) in runs {
        assert_eq!(
            (ran.out, ran.exit),
            (vec![line.to_owned(), one_unexplained()], 1),
            "{line}"
        );
    }
}

/// An explanation that covers nothing is a difference, beside an extra it does not cover or one that another covers.
///
/// Scenario: the members are five runs: `tests/test_d.py` added at `b3 c3`, explained at `b2 c2` alone; the same, explained by the decision `b3 c3` as a whole, which covers no test; the same, explained at `b3 c3` and also at `b2 c2`; the same, explained at every decision and also at `b3 c3`, which covers it first; and the store on both sides with an explanation of `tests/test_d.py` at `b2 c2`.
///
/// Expected behavior:
/// - the first two print the extra as unexplained, then that the explanation, of the test at `b2 c2` and of the decision `b3 c3`, covers nothing, then that 1 decision is unexplained;
/// - the third prints that the explanation at `b2 c2` covers nothing, then the extra explained at `b3 c3`, then that the comparison is unexplained with 1 decision an explained superset and none unexplained;
/// - the fourth prints that the explanation at every decision covers nothing, then the extra explained at `b3 c3` by its own reason, then the same last line as the third;
/// - the fifth prints that the explanation covers nothing, then that the comparison is unexplained with every decision equal;
/// - each exits `1`.
#[test]
fn an_explanation_that_covers_nothing_is_a_difference() {
    let at = |base: &str, commit: &str, test: Option<&str>, reason: &str| {
        let mut given: Value = json!({"base": base, "commit": commit, "reason": reason});
        if let Some(test) = test {
            given["test"] = json!(test);
        }
        given
    };
    let elsewhere = "unexplained: the explanation of the test `tests/test_d.py` at b2 c2 covers nothing that the records select beyond the oracle.";
    let runs = [
        (
            compared(&oracle(&store()), &added(), Some(&[at("b2", "c2", Some("tests/test_d.py"), "Covers nothing.")])),
            vec![EXTRA.to_owned(), elsewhere.to_owned(), one_unexplained()],
        ),
        (
            compared(&oracle(&store()), &added(), Some(&[at("b3", "c3", None, "Covers nothing.")])),
            vec![
                EXTRA.to_owned(),
                "unexplained: the explanation of the decision b3 c3 covers nothing that the records select beyond the oracle.".to_owned(),
                one_unexplained(),
            ],
        ),
        (
            compared(
                &oracle(&store()),
                &added(),
                Some(&[
                    at("b3", "c3", Some("tests/test_d.py"), "A planted extra."),
                    at("b2", "c2", Some("tests/test_d.py"), "Covers nothing."),
                ]),
            ),
            vec![
                elsewhere.to_owned(),
                "explained: b3 c3 `tests/test_d.py`: A planted extra.".to_owned(),
                outcome("unexplained", 4, [3, 1, 0], [0, 0], 3),
            ],
        ),
        (
            compared(
                &oracle(&store()),
                &added(),
                Some(&[
                    json!({"test": "tests/test_d.py", "reason": "Covers nothing."}),
                    at("b3", "c3", Some("tests/test_d.py"), "A planted extra."),
                ]),
            ),
            vec![
                "unexplained: the explanation of the test `tests/test_d.py` at every decision covers nothing that the records select beyond the oracle.".to_owned(),
                "explained: b3 c3 `tests/test_d.py`: A planted extra.".to_owned(),
                outcome("unexplained", 4, [3, 1, 0], [0, 0], 3),
            ],
        ),
        (
            compared(&oracle(&store()), &records(&store()), Some(&[at("b2", "c2", Some("tests/test_d.py"), "Covers nothing.")])),
            vec![elsewhere.to_owned(), outcome("unexplained", 4, [4, 0, 0], [0, 0], 3)],
        ),
    ];

    for (member, (ran, lines)) in runs.into_iter().enumerate() {
        assert_eq!((ran.out, ran.exit), (lines, 1), "member {member}");
    }
}
