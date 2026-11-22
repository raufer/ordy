// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an explanation may cover: an extra of the engine's alone, at one commit or at every commit; never a place where the engine says less, nor a rule that a side did not judge.

use std::collections::BTreeMap;

use formats::Verdict;

use super::super::{Difference, Explained, Failure, Outcome, compare};
use super::given::{answers, explained, explanation, oracle, print};
use crate::explained::Explanation;
use crate::{Answer, Answers, Commit, Judged};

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
            explained("c1", "no-client", Some(["app.c", "app.client"])),
            explained("c2", "no-client", Some(["app.b", "app.client"])),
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
        explained: vec![explained("c1", "no-client", Some(["app.b", "app.client"]))],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 1));
}

/// A rule that neither side judged is equal there, a verdict where the oracle has none may be explained, and no verdict where the oracle has one never is.
///
/// Scenario: the members are three pairs of answers at `c1` for `custom`, beside `no-client`, which both sides keep: neither side judges `custom`; the oracle does not judge it and the engine keeps it; the oracle keeps it and the engine does not judge it. Each is compared with no explanation and with an explanation of `custom` as a whole.
///
/// Expected behavior:
/// - neither judging is equal, exit `0`, with no explanation; with one, the explanation covers nothing and is a difference;
/// - the engine's verdict where the oracle has none is unexplained, exit `1`, with no explanation, and an explained superset, exit `0`, with one;
/// - no verdict of the engine's where the oracle keeps is unexplained, exit `1`, either way, and the explanation is a difference too.
#[test]
fn a_rule_neither_side_judged_is_equal_and_a_verdict_the_oracle_lacks_may_be_explained() {
    let side = |verdict| {
        answers(&[(
            "c1",
            &[("custom", verdict, &[]), ("no-client", Verdict::Kept, &[])],
        )])
    };
    let whole = explanation("custom", None, None);
    let unjudged = |oracle, engine| Difference::NotJudged {
        commit: "c1".to_owned(),
        rule: "custom".to_owned(),
        oracle,
        engine,
    };
    let unexplained = |differences| Outcome::Unexplained {
        differences,
        explained: Vec::new(),
    };
    let members = [
        (
            (Verdict::NotJudged, Verdict::NotJudged),
            (Outcome::Equal, 0),
            (unexplained(vec![Difference::Unused(whole.clone())]), 1),
        ),
        (
            (Verdict::NotJudged, Verdict::Kept),
            (
                unexplained(vec![unjudged(Verdict::NotJudged, Verdict::Kept)]),
                1,
            ),
            (
                Outcome::ExplainedSuperset {
                    explained: vec![explained("c1", "custom", None)],
                },
                0,
            ),
        ),
        (
            (Verdict::Kept, Verdict::NotJudged),
            (
                unexplained(vec![unjudged(Verdict::Kept, Verdict::NotJudged)]),
                1,
            ),
            (
                unexplained(vec![
                    unjudged(Verdict::Kept, Verdict::NotJudged),
                    Difference::Overreach(whole.clone()),
                ]),
                1,
            ),
        ),
    ];

    for ((oracle_verdict, engine_verdict), (bare, bare_exit), (covered, covered_exit)) in members {
        let (oracle_side, engine) = (side(oracle_verdict), side(engine_verdict));
        let without = compare(&oracle_side, &engine, &[]).unwrap();
        let with = compare(&oracle_side, &engine, std::slice::from_ref(&whole)).unwrap();
        assert_eq!(
            (&without.outcome, without.outcome.exit()),
            (&bare, bare_exit),
            "{oracle_verdict:?}, {engine_verdict:?}"
        );
        assert_eq!(
            (&with.outcome, with.outcome.exit()),
            (&covered, covered_exit),
            "{oracle_verdict:?}, {engine_verdict:?}"
        );
    }
}

/// A rule that the engine alone judges may be explained.
///
/// Scenario: at `c1` the oracle keeps `no-client`, and the engine keeps it and judges `extra`, kept; an explanation of `extra` as a whole is given.
///
/// Expected behavior:
/// - the outcome is an explained superset of `extra`, exit `0`.
#[test]
fn a_rule_that_the_engine_alone_judges_may_be_explained() {
    let oracle_side = answers(&[("c1", &[("no-client", Verdict::Kept, &[])])]);
    let engine = answers(&[(
        "c1",
        &[
            ("extra", Verdict::Kept, &[]),
            ("no-client", Verdict::Kept, &[]),
        ],
    )]);

    let compared = compare(&oracle_side, &engine, &[explanation("extra", None, None)]).unwrap();

    let expected = Outcome::ExplainedSuperset {
        explained: vec![explained("c1", "extra", None)],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 0));
}

/// Returns the pairs of sides at `c2` of the test below, each with an explanation of the place where the engine says less, or does not judge, and the difference that the place is.
fn places_where_the_engine_says_less() -> Vec<(Answers, Answers, Explanation, Difference)> {
    let (c2, rule, pair) = (
        "c2".to_owned(),
        "no-client".to_owned(),
        ["app.a", "app.client"],
    );
    let broken_by = answers(&[("c2", &[("no-client", Verdict::Broken, &[pair])])]);
    let whole = explanation("no-client", None, None);
    let by_pair = explanation("no-client", Some(pair), None);
    vec![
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
                rule: rule.clone(),
            },
        ),
        (
            answers(&[("c2", &[("no-client", Verdict::Broken, &[])])]),
            answers(&[("c2", &[("no-client", Verdict::Kept, &[])])]),
            explanation("no-client", None, Some("c2")),
            Difference::Verdict {
                commit: c2.clone(),
                rule: rule.clone(),
                oracle: Verdict::Broken,
                engine: Verdict::Kept,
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
    ]
}

/// No explanation turns an engine that says less than the oracle into a superset: the difference stays, and the explanation is one too.
///
/// Scenario: the members are six pairs of sides at `c2`, each with an explanation of the place where the engine says less, or does not judge: the oracle breaks the rule by no pair and the engine keeps it; the oracle breaks it by a pair and the engine does not judge it; the oracle's pair is missing from the engine's broken rule, explained by its fingerprint; the engine does not answer the rule; the engine answers as the oracle does and adds a rule `late` that it does not judge; and the first pair again, with an explanation of `c2` alone.
///
/// Expected behavior:
/// - there are six pairs;
/// - each comparison is unexplained, exit `1`, with exactly the difference listed beside it and then the explanation as an overreach, and nothing explained.
#[test]
fn no_explanation_turns_an_engine_that_says_less_into_a_superset() {
    let members = places_where_the_engine_says_less();

    assert_eq!(members.len(), 6);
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

/// An explanation of one commit is tried before one of every commit, so that each extra gets the reason meant for it.
///
/// Scenario: the engine adds the same breach at `c1` and at `c2`; one explanation covers it at every commit, with the reason `every`, and a second covers it at `c1` alone, with the reason `c1`.
///
/// Expected behavior:
/// - the outcome is an explained superset, exit `0`, whose extra at `c1` gives the reason `c1` and whose extra at `c2` gives the reason `every`.
#[test]
fn an_explanation_of_one_commit_is_tried_before_one_of_every_commit() {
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
    let reasoned = |commit: Option<&str>, reason: &str| Explanation {
        reason: reason.to_owned(),
        ..explanation("no-client", Some(["app.b", "app.client"]), commit)
    };
    let explanations = [reasoned(None, "every"), reasoned(Some("c1"), "c1")];

    let compared = compare(&oracle(), &engine, &explanations).unwrap();

    let extra = |commit: &str, reason: &str| Explained {
        reason: reason.to_owned(),
        ..explained(commit, "no-client", Some(["app.b", "app.client"]))
    };
    let expected = Outcome::ExplainedSuperset {
        explained: vec![extra("c1", "c1"), extra("c2", "every")],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 0));
}

/// An explanation that covers an extra at one commit and names a place where the engine says less at another is a difference.
///
/// Scenario: an explanation of `no-client` as a whole, at every commit; at `c1` the engine raises the oracle's kept to possibly broken with no breach, which the explanation covers; at `c2` the engine keeps what the oracle breaks by a pair.
///
/// Expected behavior:
/// - the outcome is unexplained, exit `1`: the missing breach and the lowered verdict at `c2`, then the explanation as an overreach;
/// - the raised verdict at `c1` is explained.
#[test]
fn an_explanation_both_used_and_overreaching_is_a_difference() {
    let engine = answers(&[
        ("c1", &[("no-client", Verdict::PossiblyBroken, &[])]),
        ("c2", &[("no-client", Verdict::Kept, &[])]),
    ]);
    let whole = explanation("no-client", None, None);

    let compared = compare(&oracle(), &engine, std::slice::from_ref(&whole)).unwrap();

    let (c2, rule) = ("c2".to_owned(), "no-client".to_owned());
    let expected = Outcome::Unexplained {
        differences: vec![
            Difference::MissingBreach {
                commit: c2.clone(),
                rule: rule.clone(),
                fingerprint: print(["app.a", "app.client"]),
            },
            Difference::Verdict {
                commit: c2,
                rule,
                oracle: Verdict::Broken,
                engine: Verdict::Kept,
            },
            Difference::Overreach(whole),
        ],
        explained: vec![explained("c1", "no-client", None)],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 1));
}

/// An explanation of a breach of an acyclic rule covers its pair in either order, as the sides' pairs are compared.
///
/// Scenario: the oracle says that `cycles` is acyclic and broken at `c1` by the pair of `app.a` and `app.b`; the engine adds the pair of `app.a` and `app.c`; the explanation gives that pair as `app.c` and `app.a`.
///
/// Expected behavior:
/// - the outcome is an explained superset, exit `0`, whose extra is the pair `app.a` and `app.c`.
#[test]
fn an_explanation_of_an_acyclic_pair_covers_it_in_either_order() {
    let judged = |pairs: &[[&str; 2]], acyclic| {
        Answer::Judged(Judged {
            verdict: Verdict::Broken,
            breaches: pairs.iter().map(|pair| print(*pair)).collect(),
            acyclic,
        })
    };
    let at_c1 = |answer| {
        BTreeMap::from([(
            "c1".to_owned(),
            Commit::Answered(BTreeMap::from([("cycles".to_owned(), answer)])),
        )])
    };
    let oracle_side = at_c1(judged(&[["app.a", "app.b"]], true));
    let engine = at_c1(judged(&[["app.a", "app.b"], ["app.a", "app.c"]], false));

    let compared = compare(
        &oracle_side,
        &engine,
        &[explanation("cycles", Some(["app.c", "app.a"]), None)],
    )
    .unwrap();

    let expected = Outcome::ExplainedSuperset {
        explained: vec![explained("c1", "cycles", Some(["app.a", "app.c"]))],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 0));
}

/// Returns the answers of `r` at `c1` and `c2`, each kept or broken by the pairs given, the oracle saying that it is acyclic at a commit where `acyclic` holds.
fn r_at(c1: (&[[&str; 2]], bool), c2: (&[[&str; 2]], bool)) -> Answers {
    let judged = |(pairs, acyclic): (&[[&str; 2]], bool)| {
        let verdict = if pairs.is_empty() {
            Verdict::Kept
        } else {
            Verdict::Broken
        };
        Answer::Judged(Judged {
            verdict,
            breaches: pairs.iter().map(|pair| print(*pair)).collect(),
            acyclic,
        })
    };
    BTreeMap::from([
        (
            "c1".to_owned(),
            Commit::Answered(BTreeMap::from([("r".to_owned(), judged(c1))])),
        ),
        (
            "c2".to_owned(),
            Commit::Answered(BTreeMap::from([("r".to_owned(), judged(c2))])),
        ),
    ])
}

/// An explanation's pair is read in order only at a commit where the oracle says that the rule is acyclic.
///
/// Scenario: the oracle keeps `r` at `c1`, where it says that `r` is acyclic, and at `c2`, where it says that `r` is not; the engine keeps `r` at `c1` and breaks it at `c2` by `app.a` to `app.b`. An explanation of `c2` gives that pair as `app.b` and `app.a`, and then as `app.a` and `app.b`.
///
/// Expected behavior:
/// - the pair given the other way round covers nothing at `c2`: the outcome is unexplained, exit `1`, by the extra breach and by the explanation, unused;
/// - the pair given as the engine gives it covers the extra: an explained superset, exit `0`.
#[test]
fn an_explanation_s_pair_is_read_in_order_only_where_the_rule_is_acyclic() {
    let oracle_side = r_at((&[], true), (&[], false));
    let engine = r_at((&[], false), (&[["app.a", "app.b"]], false));
    let reversed = explanation("r", Some(["app.b", "app.a"]), Some("c2"));

    let (other_way, as_given) = (
        compare(&oracle_side, &engine, std::slice::from_ref(&reversed)).unwrap(),
        compare(
            &oracle_side,
            &engine,
            &[explanation("r", Some(["app.a", "app.b"]), Some("c2"))],
        )
        .unwrap(),
    );

    let extra = Difference::ExtraBreach {
        commit: "c2".to_owned(),
        rule: "r".to_owned(),
        fingerprint: print(["app.a", "app.b"]),
    };
    let unexplained = Outcome::Unexplained {
        differences: vec![extra, Difference::Unused(reversed)],
        explained: Vec::new(),
    };
    let superset = Outcome::ExplainedSuperset {
        explained: vec![explained("c2", "r", Some(["app.a", "app.b"]))],
    };
    assert_eq!(
        (&other_way.outcome, other_way.outcome.exit()),
        (&unexplained, 1)
    );
    assert_eq!((&as_given.outcome, as_given.outcome.exit()), (&superset, 0));
}

/// One pair of an acyclic rule explained twice, once in each order, is refused, and where the rule is not acyclic the two are two explanations.
///
/// Scenario: two explanations of `r` at every commit give the pair `app.a` and `app.c` in each order; the oracle breaks `r` by `app.a` and `app.b` at `c1` and `c2`, and the engine adds `app.a` and `app.c` at each; first the oracle says that `r` is acyclic at `c2`, then at neither commit.
///
/// Expected behavior:
/// - where `r` is acyclic at `c2`, the comparison fails as one breach explained twice at `c2`, naming the second explanation;
/// - where it is acyclic at neither, the first explanation covers each extra and the second covers nothing: unexplained, exit `1`, by the second.
#[test]
fn one_acyclic_pair_explained_twice_is_refused_and_two_pairs_of_another_rule_are_two() {
    let (broken, added): (&[[&str; 2]], &[[&str; 2]]) = (
        &[["app.a", "app.b"]],
        &[["app.a", "app.b"], ["app.a", "app.c"]],
    );
    let explanations = [
        explanation("r", Some(["app.a", "app.c"]), None),
        explanation("r", Some(["app.c", "app.a"]), None),
    ];
    let engine = r_at((added, false), (added, false));

    let (acyclic, not) = (
        compare(
            &r_at((broken, false), (broken, true)),
            &engine,
            &explanations,
        ),
        compare(
            &r_at((broken, false), (broken, false)),
            &engine,
            &explanations,
        )
        .unwrap(),
    );

    assert_eq!(
        acyclic,
        Err(Failure::ExplainedTwice {
            commit: "c2".to_owned(),
            given: explanations[1].clone()
        })
    );
    let expected = Outcome::Unexplained {
        differences: vec![Difference::Unused(explanations[1].clone())],
        explained: vec![
            explained("c1", "r", Some(["app.a", "app.c"])),
            explained("c2", "r", Some(["app.a", "app.c"])),
        ],
    };
    assert_eq!((&not.outcome, not.outcome.exit()), (&expected, 1));
}
