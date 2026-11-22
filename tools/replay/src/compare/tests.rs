// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparer held like a guard: each outcome and its exit, a planted difference of each kind red, an extra explained, and no empty or failed side read as a pass.

use std::collections::BTreeMap;

use formats::Verdict;

use super::{Comparison, Difference, Explained, Failed, Failure, Outcome, Side, compare};
use crate::explained::Explanation;
use crate::{Answer, Answers, Commit, Judged};

/// A rule's answer at a commit: its id, its verdict and the pairs of its breaches.
type Rule<'a> = (&'a str, Verdict, &'a [[&'a str; 2]]);

/// Returns the answers in which each commit of `commits` answers its rules.
fn answers(commits: &[(&str, &[Rule<'_>])]) -> Answers {
    commits
        .iter()
        .map(|(commit, rules)| {
            let rules = rules
                .iter()
                .map(|(id, verdict, pairs)| {
                    let breaches = pairs
                        .iter()
                        .map(|pair| pair.map(str::to_owned).to_vec())
                        .collect();
                    (
                        (*id).to_owned(),
                        Answer::Judged(Judged {
                            verdict: *verdict,
                            breaches,
                        }),
                    )
                })
                .collect();
            ((*commit).to_owned(), Commit::Answered(rules))
        })
        .collect()
}

/// Returns the explanation of `rule`'s breach `pair`, or of the rule as a whole for none, at `commit` or at every commit for none.
fn explanation(rule: &str, pair: Option<[&str; 2]>, commit: Option<&str>) -> Explanation {
    Explanation {
        rule: rule.to_owned(),
        fingerprint: pair.map(|pair| pair.map(str::to_owned).to_vec()),
        commit: commit.map(str::to_owned),
        reason: "The engine counts the parent package.".to_owned(),
    }
}

/// Returns the fingerprint of the pair `pair`.
fn print(pair: [&str; 2]) -> Vec<String> {
    pair.map(str::to_owned).to_vec()
}

/// The oracle's answers that the tests start from: at `c1` a rule kept, at `c2` the same rule broken by one pair.
fn oracle() -> Answers {
    answers(&[
        ("c1", &[("no-client", Verdict::Kept, &[])]),
        (
            "c2",
            &[("no-client", Verdict::Broken, &[["app.a", "app.client"]])],
        ),
    ])
}

/// Two sides that answer alike compare equal, exit `0`, and say how much they compared.
///
/// Scenario: the engine answers exactly what the oracle answers, at two commits, and the oracle answers a third commit alone.
///
/// Expected behavior:
/// - the outcome is equal, and its exit `0`;
/// - 2 commits and 2 rules were compared, and the oracle alone answers 1 commit, the engine none.
#[test]
fn two_sides_that_answer_alike_compare_equal_and_exit_0() {
    let mut oracle_side = oracle();
    oracle_side.extend(answers(&[("c3", &[("no-client", Verdict::Kept, &[])])]));

    let compared = compare(&oracle_side, &oracle(), &[]);

    let compared = compared.unwrap();
    assert_eq!(
        (&compared.outcome, compared.outcome.exit()),
        (&Outcome::Equal, 0)
    );
    assert_eq!(
        (
            compared.commits,
            compared.rules,
            compared.oracle_alone,
            compared.engine_alone
        ),
        (2, 2, 1, 0)
    );
}

/// Returns the engines that plant a difference in the breaches of `c2`, each with the differences it plants: the breach dropped and the verdict kept; the breach dropped and the verdict left broken; a breach added.
fn planted_in_the_breaches() -> [(Answers, Vec<Difference>); 3] {
    let (c2, rule) = ("c2".to_owned(), "no-client".to_owned());
    let kept_at_c1: (&str, &[Rule<'_>]) = ("c1", &[("no-client", Verdict::Kept, &[])]);
    let missing = Difference::MissingBreach {
        commit: c2.clone(),
        rule: rule.clone(),
        fingerprint: print(["app.a", "app.client"]),
    };
    let lowered = Difference::Verdict {
        commit: c2.clone(),
        rule: rule.clone(),
        oracle: Verdict::Broken,
        engine: Verdict::Kept,
    };
    let extra = Difference::ExtraBreach {
        commit: c2,
        rule,
        fingerprint: print(["app.b", "app.client"]),
    };
    let two_pairs = [["app.a", "app.client"], ["app.b", "app.client"]];
    [
        (
            answers(&[kept_at_c1, ("c2", &[("no-client", Verdict::Kept, &[])])]),
            vec![missing.clone(), lowered],
        ),
        (
            answers(&[kept_at_c1, ("c2", &[("no-client", Verdict::Broken, &[])])]),
            vec![missing],
        ),
        (
            answers(&[
                kept_at_c1,
                ("c2", &[("no-client", Verdict::Broken, &two_pairs)]),
            ]),
            vec![extra],
        ),
    ]
}

/// Returns the engines that plant a difference in the rules of `c1`, each with the differences it plants: the verdict raised to broken with no breach; the rule dropped; a rule added; the rule not judged.
fn planted_in_the_rules() -> [(Answers, Vec<Difference>); 4] {
    let (c1, rule) = ("c1".to_owned(), "no-client".to_owned());
    let broken_pair = [["app.a", "app.client"]];
    let c2: (&str, &[Rule<'_>]) = ("c2", &[("no-client", Verdict::Broken, &broken_pair)]);
    let added: &[Rule<'_>] = &[
        ("extra", Verdict::Kept, &[]),
        ("no-client", Verdict::Kept, &[]),
    ];
    [
        (
            answers(&[("c1", &[("no-client", Verdict::Broken, &[])]), c2]),
            vec![Difference::Verdict {
                commit: c1.clone(),
                rule: rule.clone(),
                oracle: Verdict::Kept,
                engine: Verdict::Broken,
            }],
        ),
        (
            answers(&[("c1", &[]), c2]),
            vec![Difference::MissingRule {
                commit: c1.clone(),
                rule: rule.clone(),
            }],
        ),
        (
            answers(&[("c1", added), c2]),
            vec![Difference::ExtraRule {
                commit: c1.clone(),
                rule: "extra".to_owned(),
            }],
        ),
        (
            answers(&[("c1", &[("no-client", Verdict::NotJudged, &[])]), c2]),
            vec![Difference::NotJudged {
                commit: c1,
                rule,
                oracle: Verdict::Kept,
                engine: Verdict::NotJudged,
            }],
        ),
    ]
}

/// Each planted difference that no explanation covers is unexplained, and exits `1`.
///
/// Scenario: the members are seven engines, each the oracle's answers with one difference planted, from the two lists above: the breach at `c2` dropped and the verdict kept; the breach dropped and the verdict left broken; a breach added at `c2`; the verdict at `c1` raised to broken with no breach; the rule dropped at `c1`; a rule added at `c1`; the rule at `c1` not judged.
///
/// Expected behavior:
/// - there are seven engines;
/// - each comparison is unexplained, with exactly the differences listed beside it, and exits `1`.
#[test]
fn each_planted_difference_that_no_explanation_covers_is_unexplained_and_exits_1() {
    let planted: Vec<(Answers, Vec<Difference>)> = planted_in_the_breaches()
        .into_iter()
        .chain(planted_in_the_rules())
        .collect();

    assert_eq!(planted.len(), 7);
    for (engine, differences) in planted {
        let compared = compare(&oracle(), &engine, &[]).unwrap();
        let expected = Outcome::Unexplained {
            differences: differences.clone(),
            explained: Vec::new(),
        };
        assert_eq!(
            (&compared.outcome, compared.outcome.exit()),
            (&expected, 1),
            "{differences:?}"
        );
    }
}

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

    let extra = |commit: &str, pair: [&str; 2]| Explained {
        commit: commit.to_owned(),
        rule: "no-client".to_owned(),
        fingerprint: Some(print(pair)),
        reason: "The engine counts the parent package.".to_owned(),
    };
    let expected = Outcome::ExplainedSuperset {
        explained: vec![
            extra("c1", ["app.c", "app.client"]),
            extra("c2", ["app.b", "app.client"]),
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
        explained: vec![Explained {
            commit: "c1".to_owned(),
            rule: "no-client".to_owned(),
            fingerprint: Some(print(["app.b", "app.client"])),
            reason: "The engine counts the parent package.".to_owned(),
        }],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 1));
}

/// A rule that a side did not judge, or that the engine alone answers, is covered only by an explanation of the rule as a whole.
///
/// Scenario: at `c1` both sides do not judge `custom`, and the engine alone answers `extra`; an explanation of each rule as a whole is given, and then none.
///
/// Expected behavior:
/// - with the explanations, the outcome is an explained superset of the two rules, exit `0`;
/// - with none, it is unexplained, exit `1`: `custom` not judged on both sides, and `extra` answered by the engine alone.
#[test]
fn a_rule_not_judged_or_answered_by_the_engine_alone_is_covered_only_by_an_explanation_of_it() {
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

    let whole = |rule: &str| Explained {
        commit: "c1".to_owned(),
        rule: rule.to_owned(),
        fingerprint: None,
        reason: "The engine counts the parent package.".to_owned(),
    };
    let explained = Outcome::ExplainedSuperset {
        explained: vec![whole("custom"), whole("extra")],
    };
    let unexplained = Outcome::Unexplained {
        differences: vec![
            Difference::NotJudged {
                commit: "c1".to_owned(),
                rule: "custom".to_owned(),
                oracle: Verdict::NotJudged,
                engine: Verdict::NotJudged,
            },
            Difference::ExtraRule {
                commit: "c1".to_owned(),
                rule: "extra".to_owned(),
            },
        ],
        explained: Vec::new(),
    };
    assert_eq!((&covered.outcome, covered.outcome.exit()), (&explained, 0));
    assert_eq!((&bare.outcome, bare.outcome.exit()), (&unexplained, 1));
}

/// Two sides that share no commit compare nothing, which is a failure and never a pass.
///
/// Scenario: the members are three pairs of sides: both empty; the oracle empty and the engine not; and two sides that answer for different commits.
///
/// Expected behavior:
/// - each comparison fails as one that compared nothing, whose exit is `2`.
#[test]
fn two_sides_that_share_no_commit_compare_nothing_which_is_a_failure() {
    let elsewhere = answers(&[("c9", &[("no-client", Verdict::Kept, &[])])]);
    let pairs = [
        (Answers::new(), Answers::new()),
        (Answers::new(), oracle()),
        (oracle(), elsewhere),
    ];

    for (oracle_side, engine) in pairs {
        let compared: Result<Comparison, Failure> = compare(&oracle_side, &engine, &[]);
        assert_eq!(compared, Err(Failure::NothingCompared));
    }
    assert_eq!(Failure::EXIT, 2);
}

/// A side that failed at a commit that both answer for, or on a rule of it, is a failure of the comparison, and never a pass.
///
/// Scenario: the oracle failed at `c2`, and the engine failed on the rule at `c1`; then the engine answers alike and the oracle fails at a commit that the engine does not answer for.
///
/// Expected behavior:
/// - the first comparison fails, naming the engine's failure on the rule at `c1` and then the oracle's at `c2`;
/// - the second compares `c1` and `c2`, equal, since the failure is at a commit of one side alone.
#[test]
fn a_side_that_failed_at_a_commit_compared_is_a_failure_and_one_elsewhere_is_not() {
    let mut oracle_side = oracle();
    oracle_side.insert(
        "c2".to_owned(),
        Commit::Failed("ImportError: no root".to_owned()),
    );
    let engine = BTreeMap::from([
        (
            "c1".to_owned(),
            Commit::Answered(BTreeMap::from([(
                "no-client".to_owned(),
                Answer::Failed("boom".to_owned()),
            )])),
        ),
        ("c2".to_owned(), oracle()["c2"].clone()),
    ]);
    let mut failed_elsewhere = oracle();
    failed_elsewhere.insert(
        "c3".to_owned(),
        Commit::Failed("ImportError: no root".to_owned()),
    );

    let (failed, elsewhere) = (
        compare(&oracle_side, &engine, &[]),
        compare(&failed_elsewhere, &oracle(), &[]),
    );

    let expected = Failure::Failed(vec![
        Failed {
            side: Side::Engine,
            commit: "c1".to_owned(),
            rule: Some("no-client".to_owned()),
            said: "boom".to_owned(),
        },
        Failed {
            side: Side::Oracle,
            commit: "c2".to_owned(),
            rule: None,
            said: "ImportError: no root".to_owned(),
        },
    ]);
    assert_eq!(failed, Err(expected));
    let elsewhere = elsewhere.unwrap();
    assert_eq!((elsewhere.outcome, elsewhere.commits), (Outcome::Equal, 2));
}
