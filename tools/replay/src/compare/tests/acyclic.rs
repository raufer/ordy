// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an explanation covers of an acyclic rule: a pair in either order where the oracle says the rule is acyclic, as given elsewhere, and one pair explained twice refused.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;

use super::super::{Difference, Failure, Outcome, compare};
use super::given::{explained, explanation, print};
use crate::{Answer, Answers, Commit, Judged};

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
            proofs: BTreeMap::new(),
            units: BTreeSet::new(),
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
            proofs: BTreeMap::new(),
            units: BTreeSet::new(),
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
