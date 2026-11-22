// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the comparer's tests start from: answers built from a short list, the oracle's answers, and explanations.

use formats::Verdict;

use super::super::Explained;
use crate::explained::Explanation;
use crate::{Answer, Answers, Commit, Judged};

/// A rule's answer at a commit: its id, its verdict and the pairs of its breaches.
pub(super) type Rule<'a> = (&'a str, Verdict, &'a [[&'a str; 2]]);

/// The reason that each explanation of the tests gives.
pub(super) const REASON: &str = "The engine counts the parent package.";

/// Returns the answers in which each commit of `commits` answers its rules, none of them acyclic.
pub(super) fn answers(commits: &[(&str, &[Rule<'_>])]) -> Answers {
    commits
        .iter()
        .map(|(commit, rules)| {
            let rules = rules
                .iter()
                .map(|(id, verdict, pairs)| {
                    let breaches = pairs.iter().map(|pair| print(*pair)).collect();
                    let judged = Judged {
                        verdict: *verdict,
                        breaches,
                        acyclic: false,
                    };
                    ((*id).to_owned(), Answer::Judged(judged))
                })
                .collect();
            ((*commit).to_owned(), Commit::Answered(rules))
        })
        .collect()
}

/// Returns the explanation of `rule`'s breach `pair`, or of the rule as a whole for none, at `commit` or at every commit for none.
pub(super) fn explanation(
    rule: &str,
    pair: Option<[&str; 2]>,
    commit: Option<&str>,
) -> Explanation {
    Explanation {
        rule: Some(rule.to_owned()),
        fingerprint: pair.map(print),
        commit: commit.map(str::to_owned),
        reason: REASON.to_owned(),
    }
}

/// Returns the explanation of the commit `commit` alone, which the engine does not answer.
pub(super) fn of_commit(commit: &str) -> Explanation {
    Explanation {
        rule: None,
        fingerprint: None,
        commit: Some(commit.to_owned()),
        reason: REASON.to_owned(),
    }
}

/// Returns the extra at `commit` of `rule` and `pair`, each or none, covered with [`REASON`].
pub(super) fn explained(commit: &str, rule: Option<&str>, pair: Option<[&str; 2]>) -> Explained {
    Explained {
        commit: commit.to_owned(),
        rule: rule.map(str::to_owned),
        fingerprint: pair.map(print),
        reason: REASON.to_owned(),
    }
}

/// Returns the fingerprint of the pair `pair`.
pub(super) fn print(pair: [&str; 2]) -> Vec<String> {
    pair.map(str::to_owned).to_vec()
}

/// The oracle's answers that the tests start from: at `c1` a rule kept, at `c2` the same rule broken by one pair.
pub(super) fn oracle() -> Answers {
    answers(&[
        ("c1", &[("no-client", Verdict::Kept, &[])]),
        (
            "c2",
            &[("no-client", Verdict::Broken, &[["app.a", "app.client"]])],
        ),
    ])
}
