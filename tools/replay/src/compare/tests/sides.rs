// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sides themselves: a commit of the oracle's that the engine does not answer, a side that answers no commit, and a side that failed.

use std::collections::BTreeMap;

use formats::Verdict;

use super::super::{Comparison, Difference, Failed, Failure, Outcome, Side, compare};
use super::given::{answers, explanation, oracle};
use crate::{Answer, Answers, Commit, Judged};

/// A commit of the oracle's that the engine does not answer is a difference that no explanation covers.
///
/// Scenario: the engine answers `c1` of the oracle's two commits; the comparison is made with no explanation, and with an explanation of the rule as a whole at `c2`.
///
/// Expected behavior:
/// - with no explanation, the outcome is unexplained, exit `1`, by the missing `c2`, with 1 commit compared and 1 of the oracle's alone;
/// - with the explanation, it is unexplained, exit `1`, by the missing `c2` and by the explanation, which covers nothing.
#[test]
fn a_commit_that_the_engine_does_not_answer_is_a_difference_that_no_explanation_covers() {
    let first: Answers = oracle()
        .into_iter()
        .filter(|(commit, _)| commit == "c1")
        .collect();
    let at_c2 = explanation("no-client", None, Some("c2"));

    let (bare, explained) = (
        compare(&oracle(), &first, &[]).unwrap(),
        compare(&oracle(), &first, std::slice::from_ref(&at_c2)).unwrap(),
    );

    let missing = Difference::MissingCommit {
        commit: "c2".to_owned(),
    };
    let unexplained = |differences| Outcome::Unexplained {
        differences,
        explained: Vec::new(),
    };
    assert_eq!(
        (&bare.outcome, bare.outcome.exit()),
        (&unexplained(vec![missing.clone()]), 1)
    );
    assert_eq!((bare.commits, bare.oracle_alone), (1, 1));
    assert_eq!(
        (&explained.outcome, explained.outcome.exit()),
        (&unexplained(vec![missing, Difference::Unused(at_c2)]), 1)
    );
}

/// Two sides that share no commit compare nothing, which is a failure and never a pass, whatever the explanations say.
///
/// Scenario: the members are four pairs of sides: both empty; the oracle empty and the engine not; the engine empty and the oracle not; and an oracle of `c1` and `c2` with an engine of `c9` alone. Each is compared with an explanation of the rule at `c2`.
///
/// Expected behavior:
/// - each comparison fails as one that compared nothing, whose exit is `2`.
#[test]
fn two_sides_that_share_no_commit_compare_nothing_which_is_a_failure() {
    let elsewhere = answers(&[("c9", &[("no-client", Verdict::Kept, &[])])]);
    let pairs = [
        (Answers::new(), Answers::new()),
        (Answers::new(), oracle()),
        (oracle(), Answers::new()),
        (oracle(), elsewhere),
    ];
    let at_c2 = [explanation("no-client", None, Some("c2"))];

    for (oracle_side, engine) in pairs {
        let compared: Result<Comparison, Failure> = compare(&oracle_side, &engine, &at_c2);
        assert_eq!(compared, Err(Failure::NothingCompared));
    }
    assert_eq!(Failure::EXIT, 2);
}

/// A side that failed at any commit, or on a rule of one, is a failure of the comparison, whether or not the other side answers that commit.
///
/// Scenario: the oracle failed at `c2`, and the engine failed on the rule at `c1`; then the engine answers as the oracle does at `c1` and `c2`, and the oracle also failed at `c3`, which the engine does not answer.
///
/// Expected behavior:
/// - the first comparison fails, naming the oracle's failure at `c2` and then the engine's on the rule at `c1`;
/// - the second fails, naming the oracle's failure at `c3`.
#[test]
fn a_side_that_failed_at_any_commit_is_a_failure_whether_or_not_the_other_answers_it() {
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
    let mut failed_alone = oracle();
    failed_alone.insert(
        "c3".to_owned(),
        Commit::Failed("ImportError: no root".to_owned()),
    );

    let (both, alone) = (
        compare(&oracle_side, &engine, &[]),
        compare(&failed_alone, &oracle(), &[]),
    );

    let failed = |side, commit: &str, rule: Option<&str>, said: &str| Failed {
        side,
        commit: commit.to_owned(),
        rule: rule.map(str::to_owned),
        said: said.to_owned(),
    };
    assert_eq!(
        both,
        Err(Failure::Failed(vec![
            failed(Side::Oracle, "c2", None, "ImportError: no root"),
            failed(Side::Engine, "c1", Some("no-client"), "boom"),
        ]))
    );
    assert_eq!(
        alone,
        Err(Failure::Failed(vec![failed(
            Side::Oracle,
            "c3",
            None,
            "ImportError: no root"
        )]))
    );
}

/// A comparison in which the oracle judges no rule at any commit that both sides answer compares nothing, which is a failure, whatever the engine judges and the explanations say.
///
/// Scenario: the oracle answers `c1` and `c2` with no rule; the engine answers both with no rule, and then judges `no-client`, kept, at each, with an explanation of `no-client` as a whole.
///
/// Expected behavior:
/// - each comparison fails as one that compared nothing.
#[test]
fn a_comparison_of_no_rule_of_the_oracle_s_compares_nothing_which_is_a_failure() {
    let empty = answers(&[("c1", &[]), ("c2", &[])]);
    let judging = answers(&[
        ("c1", &[("no-client", Verdict::Kept, &[])]),
        ("c2", &[("no-client", Verdict::Kept, &[])]),
    ]);
    let whole = [explanation("no-client", None, None)];

    let (bare, explained) = (
        compare(&empty, &empty, &[]),
        compare(&empty, &judging, &whole),
    );

    assert_eq!(bare, Err(Failure::NothingCompared));
    assert_eq!(explained, Err(Failure::NothingCompared));
}

/// An engine that gives one breach of an acyclic rule twice, once in each order, fails the comparison.
///
/// Scenario: the oracle says that `cycles` is acyclic and broken at `c1` by the pair of `app.a` and `app.b`; the engine gives that pair and the same pair the other way round.
///
/// Expected behavior:
/// - the comparison fails, naming the engine at `c1` on `cycles`, and why.
#[test]
fn an_engine_that_gives_one_acyclic_breach_twice_fails_the_comparison() {
    let pair = |one: &str, two: &str| vec![one.to_owned(), two.to_owned()];
    let judged = |breaches: Vec<Vec<String>>, acyclic| {
        Answer::Judged(Judged {
            verdict: Verdict::Broken,
            breaches: breaches.into_iter().collect(),
            acyclic,
        })
    };
    let at_c1 = |answer| {
        BTreeMap::from([(
            "c1".to_owned(),
            Commit::Answered(BTreeMap::from([("cycles".to_owned(), answer)])),
        )])
    };
    let oracle_side = at_c1(judged(vec![pair("app.a", "app.b")], true));
    let engine = at_c1(judged(
        vec![pair("app.a", "app.b"), pair("app.b", "app.a")],
        false,
    ));

    let compared = compare(&oracle_side, &engine, &[]);

    let expected = Failed {
        side: Side::Engine,
        commit: "c1".to_owned(),
        rule: Some("cycles".to_owned()),
        said: "two findings are one breach once each pair's members are in the order of 2.1 of `docs/spec/rules.md`".to_owned(),
    };
    assert_eq!(compared, Err(Failure::Failed(vec![expected])));
}
