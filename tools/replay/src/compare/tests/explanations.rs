// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an explanation may cover: an extra of the engine's alone, at one commit or at every commit; never a place where the engine says less, nor a rule that a side did not judge.

use formats::Verdict;

use super::super::{Difference, Outcome, compare};
use super::given::{answers, explained, explanation, oracle, print};

/// Extras that explanations cover make an explained superset, which exits `0`, a raised verdict included.
///
/// Scenario: the engine adds a breach at `c2`, and at `c1` breaks the rule that the oracle keeps by one breach of its own; an explanation covers each of the two pairs, at every commit.
///
/// Expected behavior:
/// - the outcome is an explained superset that holds the two extras, `c1`'s first, each with its reason, and exits `0`.
#[test]
fn extras_that_explanations_cover_make_an_explained_superset_that_exits_0() {
    let engine = answers(&[
        (
            "c1",
            &[("no-client", Verdict::Broken, &[["app.c", "app.client"]])],
        ),
        (
            "c2",
            &[(
                "no-client",
                Verdict::Broken,
                &[["app.a", "app.client"], ["app.b", "app.client"]],
            )],
        ),
    ]);
    let explanations = [
        explanation("no-client", Some(["app.b", "app.client"]), None),
        explanation("no-client", Some(["app.c", "app.client"]), None),
    ];

    let compared = compare(&oracle(), &engine, &explanations).unwrap();

    let expected = Outcome::ExplainedSuperset {
        explained: vec![
            explained("c1", Some("no-client"), Some(["app.c", "app.client"])),
            explained("c2", Some("no-client"), Some(["app.b", "app.client"])),
        ],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 0));
}

/// An explanation of one commit covers that commit alone, and one that covers nothing is itself a difference.
///
/// Scenario: the engine adds the same breach at `c1` and at `c2`; one explanation covers it at `c1` alone, and a second explains a pair that no side finds.
///
/// Expected behavior:
/// - the outcome is unexplained, exit `1`: the extra at `c2` is a difference, and so is the explanation that covers nothing;
/// - the extra at `c1` is explained.
#[test]
fn an_explanation_of_one_commit_covers_it_alone_and_one_that_covers_nothing_is_a_difference() {
    let engine = answers(&[
        (
            "c1",
            &[("no-client", Verdict::Broken, &[["app.b", "app.client"]])],
        ),
        (
            "c2",
            &[(
                "no-client",
                Verdict::Broken,
                &[["app.a", "app.client"], ["app.b", "app.client"]],
            )],
        ),
    ]);
    let explanations = [
        explanation("no-client", Some(["app.b", "app.client"]), Some("c1")),
        explanation("no-client", Some(["app.z", "app.client"]), None),
    ];

    let compared = compare(&oracle(), &engine, &explanations).unwrap();

    let expected = Outcome::Unexplained {
        differences: vec![
            Difference::ExtraBreach {
                commit: "c2".to_owned(),
                rule: "no-client".to_owned(),
                fingerprint: print(["app.b", "app.client"]),
            },
            Difference::Unused(explanations[1].clone()),
        ],
        explained: vec![explained(
            "c1",
            Some("no-client"),
            Some(["app.b", "app.client"]),
        )],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 1));
}

/// A rule that the engine alone judges may be explained, and a rule that a side did not judge never is: its explanation is a difference.
///
/// Scenario: at `c1` both sides do not judge `custom`, and the engine alone judges `extra`, kept; the comparison is made with an explanation of each rule as a whole, and with none.
///
/// Expected behavior:
/// - with the explanations, the outcome is unexplained, exit `1`: `custom` not judged on both sides, and its explanation a difference; `extra` is explained;
/// - with none, it is unexplained, exit `1`: `custom` not judged on both sides, and `extra` answered by the engine alone.
#[test]
fn a_rule_the_engine_alone_judges_may_be_explained_and_one_not_judged_never_is() {
    let oracle_side = answers(&[("c1", &[("custom", Verdict::NotJudged, &[])])]);
    let engine = answers(&[(
        "c1",
        &[
            ("custom", Verdict::NotJudged, &[]),
            ("extra", Verdict::Kept, &[]),
        ],
    )]);
    let explanations = [
        explanation("custom", None, None),
        explanation("extra", None, None),
    ];

    let (covered, bare) = (
        compare(&oracle_side, &engine, &explanations).unwrap(),
        compare(&oracle_side, &engine, &[]).unwrap(),
    );

    let unjudged = Difference::NotJudged {
        commit: "c1".to_owned(),
        rule: "custom".to_owned(),
        oracle: Verdict::NotJudged,
        engine: Verdict::NotJudged,
    };
    let with = Outcome::Unexplained {
        differences: vec![
            unjudged.clone(),
            Difference::Overreach(explanations[0].clone()),
        ],
        explained: vec![explained("c1", Some("extra"), None)],
    };
    let without = Outcome::Unexplained {
        differences: vec![
            unjudged,
            Difference::ExtraRule {
                commit: "c1".to_owned(),
                rule: "extra".to_owned(),
            },
        ],
        explained: Vec::new(),
    };
    assert_eq!((&covered.outcome, covered.outcome.exit()), (&with, 1));
    assert_eq!((&bare.outcome, bare.outcome.exit()), (&without, 1));
}

/// No explanation turns an engine that says less than the oracle into a superset: the difference stays, and the explanation is one too.
///
/// Scenario: the members are five pairs of sides at `c2`, each with an explanation of the place where the engine says less, or does not judge: the oracle breaks the rule by no pair and the engine keeps it; the oracle breaks it by a pair and the engine does not judge it; the oracle's pair is missing from the engine's broken rule, explained by its fingerprint; the engine does not answer the rule; the engine answers as the oracle does and adds a rule `late` that it does not judge.
///
/// Expected behavior:
/// - each comparison is unexplained, exit `1`, with exactly the difference listed beside it and then the explanation as an overreach, and nothing explained.
#[test]
fn no_explanation_turns_an_engine_that_says_less_into_a_superset() {
    let (c2, rule, pair) = (
        "c2".to_owned(),
        "no-client".to_owned(),
        ["app.a", "app.client"],
    );
    let broken_by = answers(&[("c2", &[("no-client", Verdict::Broken, &[pair])])]);
    let whole = explanation("no-client", None, None);
    let by_pair = explanation("no-client", Some(pair), None);
    let members = [
        (
            answers(&[("c2", &[("no-client", Verdict::Broken, &[])])]),
            answers(&[("c2", &[("no-client", Verdict::Kept, &[])])]),
            whole.clone(),
            Difference::Verdict {
                commit: c2.clone(),
                rule: rule.clone(),
                oracle: Verdict::Broken,
                engine: Verdict::Kept,
            },
        ),
        (
            broken_by.clone(),
            answers(&[("c2", &[("no-client", Verdict::NotJudged, &[])])]),
            whole.clone(),
            Difference::NotJudged {
                commit: c2.clone(),
                rule: rule.clone(),
                oracle: Verdict::Broken,
                engine: Verdict::NotJudged,
            },
        ),
        (
            broken_by.clone(),
            answers(&[("c2", &[("no-client", Verdict::Broken, &[])])]),
            by_pair,
            Difference::MissingBreach {
                commit: c2.clone(),
                rule: rule.clone(),
                fingerprint: print(pair),
            },
        ),
        (
            broken_by.clone(),
            answers(&[("c2", &[])]),
            whole,
            Difference::MissingRule {
                commit: c2.clone(),
                rule,
            },
        ),
        (
            broken_by,
            answers(&[(
                "c2",
                &[
                    ("late", Verdict::NotJudged, &[]),
                    ("no-client", Verdict::Broken, &[pair]),
                ],
            )]),
            explanation("late", None, None),
            Difference::ExtraRule {
                commit: c2,
                rule: "late".to_owned(),
            },
        ),
    ];

    for (oracle_side, engine, given, difference) in members {
        let compared = compare(&oracle_side, &engine, std::slice::from_ref(&given)).unwrap();
        let expected = Outcome::Unexplained {
            differences: vec![difference.clone(), Difference::Overreach(given)],
            explained: Vec::new(),
        };
        assert_eq!(
            (&compared.outcome, compared.outcome.exit()),
            (&expected, 1),
            "{difference:?}"
        );
    }
}
