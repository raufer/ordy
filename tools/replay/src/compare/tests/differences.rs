// SPDX-License-Identifier: MIT OR Apache-2.0
//! The differences of two sides that no explanation is given for: two sides alike compare equal, each planted difference is red, and an acyclic rule's pair is compared in one order.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;

use super::super::{Difference, Outcome, compare};
use super::given::{Rule, answers, oracle, print};
use crate::{Answer, Answers, Commit, Judged};

/// Two sides that answer alike compare equal, exit `0`, and say how much they compared.
///
/// Scenario: the engine answers exactly what the oracle answers at its two commits, and answers a third commit alone.
///
/// Expected behavior:
/// - the outcome is equal, and its exit `0`;
/// - 2 commits and 2 rules were compared, and the oracle alone answers no commit, the engine 1.
#[test]
fn two_sides_that_answer_alike_compare_equal_and_exit_0() {
    let mut engine = oracle();
    engine.extend(answers(&[("c3", &[("no-client", Verdict::Kept, &[])])]));

    let compared = compare(&oracle(), &engine, &[]);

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
        (2, 2, 0, 1)
    );
}

/// Returns the engines that plant a difference in the breaches of `c2`, each with the differences it plants: the breach dropped and the verdict kept; the breach dropped and the verdict left broken; a breach added; the breach kept and the verdict lowered to possibly broken.
fn planted_in_the_breaches() -> [(Answers, Vec<Difference>); 4] {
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
        commit: c2.clone(),
        rule: rule.clone(),
        fingerprint: print(["app.b", "app.client"]),
    };
    let possibly = Difference::Verdict {
        commit: c2,
        rule,
        oracle: Verdict::Broken,
        engine: Verdict::PossiblyBroken,
    };
    let broken_pair = [["app.a", "app.client"]];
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
        (
            answers(&[
                kept_at_c1,
                (
                    "c2",
                    &[("no-client", Verdict::PossiblyBroken, &broken_pair)],
                ),
            ]),
            vec![possibly],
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
/// Scenario: the members are eight engines, each the oracle's answers with one difference planted, from the two lists above: the breach at `c2` dropped and the verdict kept; the breach dropped and the verdict left broken; a breach added at `c2`; the breach kept and the verdict lowered to possibly broken; the verdict at `c1` raised to broken with no breach; the rule dropped at `c1`; a rule added at `c1`; the rule at `c1` not judged.
///
/// Expected behavior:
/// - there are eight engines;
/// - each comparison is unexplained, with exactly the differences listed beside it, and exits `1`.
#[test]
fn each_planted_difference_that_no_explanation_covers_is_unexplained_and_exits_1() {
    let planted: Vec<(Answers, Vec<Difference>)> = planted_in_the_breaches()
        .into_iter()
        .chain(planted_in_the_rules())
        .collect();

    assert_eq!(planted.len(), 8);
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

/// Returns the answer of a rule that `pair` breaks, which says nothing of whether the rule is acyclic.
fn broken_by(pair: [&str; 2]) -> Judged {
    Judged {
        verdict: Verdict::Broken,
        breaches: [print(pair)].into(),
        proofs: BTreeMap::new(),
        units: BTreeSet::new(),
        acyclic: false,
    }
}

/// Returns the answers at `c1` of the rules `cycles`, as `cycles` gives it, and `forbid`, as `forbid` gives it.
fn pairs(cycles: Judged, forbid: Judged) -> Answers {
    let rules = BTreeMap::from([
        ("cycles".to_owned(), Answer::Judged(cycles)),
        ("forbid".to_owned(), Answer::Judged(forbid)),
    ]);
    BTreeMap::from([("c1".to_owned(), Commit::Answered(rules))])
}

/// An acyclic rule's pair is compared with its two members in one order, and another rule's pair in its own order.
///
/// Scenario: the oracle says that `cycles` is acyclic, and that each of `cycles` and `forbid` is broken by the pair of `app.a` and `app.b`, in that order; the engine finds each broken by the pair of `app.b` and `app.a`.
///
/// Expected behavior:
/// - the outcome is unexplained, exit `1`, by `forbid` alone: the oracle's pair missing, and the engine's added;
/// - `cycles` differs in nothing.
#[test]
fn an_acyclic_rule_s_pair_is_compared_in_one_order_and_another_rule_s_in_its_own() {
    let acyclic = Judged {
        acyclic: true,
        ..broken_by(["app.a", "app.b"])
    };
    let oracle_side = pairs(acyclic, broken_by(["app.a", "app.b"]));
    let engine = pairs(broken_by(["app.b", "app.a"]), broken_by(["app.b", "app.a"]));

    let compared = compare(&oracle_side, &engine, &[]).unwrap();

    let (commit, rule) = ("c1".to_owned(), "forbid".to_owned());
    let expected = Outcome::Unexplained {
        differences: vec![
            Difference::MissingBreach {
                commit: commit.clone(),
                rule: rule.clone(),
                fingerprint: print(["app.a", "app.b"]),
            },
            Difference::ExtraBreach {
                commit,
                rule,
                fingerprint: print(["app.b", "app.a"]),
            },
        ],
        explained: Vec::new(),
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 1));
}
