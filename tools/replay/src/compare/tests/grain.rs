// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's breaches held at the oracle's own grain: what stands under a pair, what is counted, and that no explanation covers a proof that the engine lacks.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;

use super::super::{Difference, Outcome, compare};
use super::given::{explained, explanation, print};
use crate::{Answer, Answers, Commit, Judged, Proof, under};

/// A fingerprint stands under a pair when it holds as many names and each is the pair's module at its place or one beneath it by dots.
///
/// Scenario: the members are eight fingerprints held against the pair of `shop.domain` and `shop.clients`: the pair's own two modules; a module beneath each; a module beneath the first alone; a second name that opens with the second module's letters, `shop.clients2`; a first name that does, `shop.domain2.a`; a first name above the pair's, `shop`; the pair's two modules the other way round; and one name alone.
///
/// Expected behavior:
/// - the first three stand under the pair;
/// - the last five do not.
#[test]
fn a_fingerprint_stands_under_a_pair_by_dots_name_for_name() {
    let pair = print(["shop.domain", "shop.clients"]);
    let members: [(&[&str], bool); 8] = [
        (&["shop.domain", "shop.clients"], true),
        (&["shop.domain.a", "shop.clients.http"], true),
        (&["shop.domain.a.b", "shop.clients"], true),
        (&["shop.domain.a", "shop.clients2"], false),
        (&["shop.domain2.a", "shop.clients.http"], false),
        (&["shop", "shop.clients.http"], false),
        (&["shop.clients", "shop.domain"], false),
        (&["shop.domain"], false),
    ];

    for (names, stands) in members {
        let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        assert_eq!(under(&names, &pair), stands, "{names:?}");
    }
}

/// Returns the answers at `c1` of the rule `no-clients`, broken by `breaches` with the proofs listed for each.
fn broken(breaches: &[([&str; 2], Vec<Proof>)]) -> Answers {
    let judged = Judged {
        verdict: Verdict::Broken,
        breaches: breaches.iter().map(|(pair, _)| print(*pair)).collect(),
        proofs: breaches
            .iter()
            .filter(|(_, proofs)| !proofs.is_empty())
            .map(|(pair, proofs)| {
                (
                    print(*pair),
                    proofs.iter().cloned().collect::<BTreeSet<_>>(),
                )
            })
            .collect(),
        units: BTreeSet::new(),
        acyclic: false,
    };
    let rules = BTreeMap::from([("no-clients".to_owned(), Answer::Judged(judged))]);
    BTreeMap::from([("c1".to_owned(), Commit::Answered(rules))])
}

/// A comparison counts the oracle's breaches and the engine's findings at the commits compared, and a pair that lists no proof asks none of the findings under it.
///
/// Scenario: the oracle breaks `no-clients` by two pairs of packages that list no proof; the engine finds three files' pairs, each under one of them, one with a chain of two hops and two with none.
///
/// Expected behavior:
/// - the outcome is equal;
/// - 2 breaches of the oracle and 3 findings of the engine were held.
#[test]
fn a_comparison_counts_the_oracle_s_breaches_and_the_engine_s_findings() {
    let oracle = broken(&[
        (["shop.domain", "shop.clients"], vec![]),
        (["shop.web", "shop.clients"], vec![]),
    ]);
    let engine = broken(&[
        (
            ["shop.domain.a", "shop.clients.http"],
            vec![Proof::Chain(2)],
        ),
        (["shop.domain.b", "shop.clients.soap"], vec![]),
        (["shop.web.views", "shop.clients.http"], vec![]),
    ]);

    let compared = compare(&oracle, &engine, &[]).unwrap();

    assert_eq!(compared.outcome, Outcome::Equal);
    assert_eq!((compared.breaches, compared.findings), (2, 3));
}

/// No explanation covers a proof that the engine lacks: a chain that is no chain, or a shortest proof that is longer, each named by an explanation, stays a difference beside the explanation.
///
/// Scenario: the oracle proves the pair of `shop.domain` and `shop.clients` by a chain of 2 imports. The members are two engines, each with one finding under the pair and an explanation: a finding whose chain is no chain, with an explanation of that finding; and a finding proved by a chain of 3, with an explanation of the oracle's pair.
///
/// Expected behavior:
/// - the first is unexplained, exit `1`, by the broken chain, by the shortest proof, which the findings do not carry, and by the explanation, which names where the engine says less;
/// - the second is unexplained, exit `1`, by the shortest proof, 2 against 3, and by the explanation, which names where the engine says less.
#[test]
fn no_explanation_covers_a_chain_that_is_no_chain_or_a_shortest_proof_that_is_longer() {
    let pair = ["shop.domain", "shop.clients"];
    let finding = ["shop.domain.a", "shop.clients.http"];
    let oracle = broken(&[(pair, vec![Proof::Chain(2)])]);
    let (commit, rule) = ("c1".to_owned(), "no-clients".to_owned());
    let length = |engine| Difference::Length {
        commit: commit.clone(),
        rule: rule.clone(),
        pair: print(pair),
        oracle: 2,
        engine,
    };
    let of_finding = explanation("no-clients", Some(finding), None);
    let of_pair = explanation("no-clients", Some(pair), None);
    let members = [
        (
            broken(&[(finding, vec![Proof::Broken])]),
            of_finding.clone(),
            vec![
                Difference::BrokenChain {
                    commit: commit.clone(),
                    rule: rule.clone(),
                    fingerprint: print(finding),
                },
                length(None),
                Difference::Overreach(of_finding),
            ],
        ),
        (
            broken(&[(finding, vec![Proof::Chain(3)])]),
            of_pair.clone(),
            vec![length(Some(3)), Difference::Overreach(of_pair)],
        ),
    ];

    for (engine, given, differences) in members {
        let compared = compare(&oracle, &engine, std::slice::from_ref(&given)).unwrap();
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

/// A finding that stands under no pair is told once, as a breach that the oracle lacks, and a pair that no finding stands under once, as a breach that the engine lacks, whatever their proofs.
///
/// Scenario: the oracle proves the pair of `shop.domain` and `shop.clients` by one direct import and a chain; the engine's one finding stands under no pair, `shop.web.views` to `shop.clients.http`, and is proved by one hop.
///
/// Expected behavior:
/// - the outcome is unexplained, exit `1`, by three differences and no more: the oracle's pair, which the engine lacks; the oracle's direct import, which no finding has; and the finding, which the oracle lacks.
#[test]
fn a_finding_under_no_pair_and_a_pair_with_no_finding_are_each_told_once() {
    let pair = ["shop.domain", "shop.clients"];
    let import = ["shop.domain.a", "shop.clients.http"];
    let finding = ["shop.web.views", "shop.clients.http"];
    let oracle = broken(&[(pair, vec![Proof::Direct(print(import)), Proof::Chain(2)])]);
    let engine = broken(&[(finding, vec![Proof::Direct(print(finding))])]);

    let compared = compare(&oracle, &engine, &[]).unwrap();

    let (commit, rule) = ("c1".to_owned(), "no-clients".to_owned());
    let expected = Outcome::Unexplained {
        differences: vec![
            Difference::MissingBreach {
                commit: commit.clone(),
                rule: rule.clone(),
                fingerprint: print(pair),
            },
            Difference::MissingImport {
                commit: commit.clone(),
                rule: rule.clone(),
                pair: print(pair),
                import: print(import),
            },
            Difference::ExtraBreach {
                commit,
                rule,
                fingerprint: print(finding),
            },
        ],
        explained: Vec::new(),
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 1));
}

/// The oracle's shortest proof of a pair is the shortest of all that it lists, a direct import before any chain.
///
/// Scenario: the oracle proves the pair of `shop.domain` and `shop.clients` by one direct import and by a chain of 4 imports; the engine's one finding under the pair is proved by that one import.
///
/// Expected behavior:
/// - the outcome is equal: the shortest proof holds 1 import on both sides.
#[test]
fn the_oracle_s_shortest_proof_of_a_pair_is_the_shortest_of_all_that_it_lists() {
    let import = ["shop.domain.a", "shop.clients.http"];
    let oracle = broken(&[(
        ["shop.domain", "shop.clients"],
        vec![Proof::Direct(print(import)), Proof::Chain(4)],
    )]);
    let engine = broken(&[(import, vec![Proof::Direct(print(import))])]);

    let compared = compare(&oracle, &engine, &[]).unwrap();

    assert_eq!(compared.outcome, Outcome::Equal);
}

/// The shortest proof under a pair is read from the findings under that pair alone.
///
/// Scenario: the oracle proves the pair of `shop.domain` and `shop.clients` by a chain of 2 imports, and the pair of `shop.web` and `shop.clients` by one direct import; the engine finds one file's pair under the first, proved by a chain of 2, and one under the second, proved by that one import.
///
/// Expected behavior:
/// - the outcome is equal: the finding under the second pair, proved by 1 import, is no shorter proof of the first.
#[test]
fn the_shortest_proof_under_a_pair_is_read_from_the_findings_under_that_pair_alone() {
    let import = ["shop.web.views", "shop.clients.http"];
    let oracle = broken(&[
        (["shop.domain", "shop.clients"], vec![Proof::Chain(2)]),
        (
            ["shop.web", "shop.clients"],
            vec![Proof::Direct(print(import))],
        ),
    ]);
    let engine = broken(&[
        (
            ["shop.domain.a", "shop.clients.http"],
            vec![Proof::Chain(2)],
        ),
        (import, vec![Proof::Direct(print(import))]),
    ]);

    let compared = compare(&oracle, &engine, &[]).unwrap();

    assert_eq!(compared.outcome, Outcome::Equal);
}

/// A chain that is not valid proves nothing whatever the oracle says of its rule: where the oracle did not judge the rule, and where it does not answer it.
///
/// Scenario: at `c1` the oracle keeps `held`, says that it did not judge `refused`, and does not answer `own`; the engine keeps `held`, and breaks `refused` and `own`, each by one finding whose chain is no chain between its two names; the rules `refused` and `own` are each explained as a whole.
///
/// Expected behavior:
/// - the outcome is unexplained, exit `1`, by the two chains and by nothing else;
/// - the explanations cover the rule that the engine alone answers and the rule that the engine alone judges, and no chain.
#[test]
fn a_chain_that_is_not_valid_proves_nothing_where_the_oracle_did_not_judge_or_answer_the_rule() {
    let finding = ["shop.domain.a", "shop.clients.http"];
    let judged = |verdict, proofs: Option<Proof>| {
        let breaches: BTreeSet<Vec<String>> = proofs.iter().map(|_| print(finding)).collect();
        Answer::Judged(Judged {
            verdict,
            proofs: proofs
                .into_iter()
                .map(|proof| (print(finding), BTreeSet::from([proof])))
                .collect(),
            breaches,
            units: BTreeSet::new(),
            acyclic: false,
        })
    };
    let at_c1 = |rules: Vec<(&str, Answer)>| -> Answers {
        let rules = rules
            .into_iter()
            .map(|(rule, answer)| (rule.to_owned(), answer));
        BTreeMap::from([("c1".to_owned(), Commit::Answered(rules.collect()))])
    };
    let oracle = at_c1(vec![
        ("held", judged(Verdict::Kept, None)),
        ("refused", judged(Verdict::NotJudged, None)),
    ]);
    let engine = at_c1(vec![
        ("held", judged(Verdict::Kept, None)),
        ("own", judged(Verdict::Broken, Some(Proof::Broken))),
        ("refused", judged(Verdict::Broken, Some(Proof::Broken))),
    ]);
    let whole = [
        explanation("own", None, None),
        explanation("refused", None, None),
    ];

    let compared = compare(&oracle, &engine, &whole).unwrap();

    let unproved = |rule: &str| Difference::BrokenChain {
        commit: "c1".to_owned(),
        rule: rule.to_owned(),
        fingerprint: print(finding),
    };
    let expected = Outcome::Unexplained {
        differences: vec![unproved("own"), unproved("refused")],
        explained: vec![
            explained("c1", "own", None),
            explained("c1", "refused", None),
        ],
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 1));
}

/// A rule whose type the oracle states at the commit in hand is read by that type: a chain that is not valid is told where the oracle says there that the rule is not acyclic, though it says at another commit that it is.
///
/// Scenario: the oracle keeps `r` at `c1`, where it says that `r` is acyclic, and at `c2`, where it says that it is not; the engine keeps `r` at `c1`, and breaks it at `c2` by one finding whose chain is no chain between its two names.
///
/// Expected behavior:
/// - the outcome is unexplained, exit `1`, by the chain at `c2`, and by the finding, which the oracle lacks.
#[test]
fn a_rule_is_read_by_the_type_that_the_oracle_states_at_the_commit_in_hand() {
    let finding = ["shop.domain.a", "shop.clients.http"];
    let r = |verdict, proof: Option<Proof>, acyclic| {
        let breaches: BTreeSet<Vec<String>> = proof.iter().map(|_| print(finding)).collect();
        let judged = Judged {
            verdict,
            proofs: proof
                .into_iter()
                .map(|proof| (print(finding), BTreeSet::from([proof])))
                .collect(),
            breaches,
            units: BTreeSet::new(),
            acyclic,
        };
        Commit::Answered(BTreeMap::from([("r".to_owned(), Answer::Judged(judged))]))
    };
    let at = |c1: Commit, c2: Commit| -> Answers {
        BTreeMap::from([("c1".to_owned(), c1), ("c2".to_owned(), c2)])
    };
    let oracle = at(r(Verdict::Kept, None, true), r(Verdict::Kept, None, false));
    let engine = at(
        r(Verdict::Kept, None, false),
        r(Verdict::Broken, Some(Proof::Broken), false),
    );

    let compared = compare(&oracle, &engine, &[]).unwrap();

    let (commit, rule) = ("c2".to_owned(), "r".to_owned());
    let expected = Outcome::Unexplained {
        differences: vec![
            Difference::BrokenChain {
                commit: commit.clone(),
                rule: rule.clone(),
                fingerprint: print(finding),
            },
            Difference::ExtraBreach {
                commit,
                rule,
                fingerprint: print(finding),
            },
        ],
        explained: Vec::new(),
    };
    assert_eq!((&compared.outcome, compared.outcome.exit()), (&expected, 1));
}
