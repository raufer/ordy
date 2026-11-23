// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two sides before they are compared: where a side failed, an acyclic pair that the engine gives twice, and one that two explanations explain.

use std::collections::{BTreeMap, BTreeSet};

use super::grain::ordered;
use super::outcome::{Failed, Side};
use crate::explained::Explanation;
use crate::{Answer, Commit, Judged};

/// Returns each failure of `side` at `commit`: at the commit itself, or on a rule of it.
pub(super) fn failures(side: Side, commit: &str, answered: &Commit) -> Vec<Failed> {
    let failed = |rule: Option<&String>, said: &String| Failed {
        side,
        commit: commit.to_owned(),
        rule: rule.cloned(),
        said: said.clone(),
    };
    match answered {
        Commit::Failed(said) => vec![failed(None, said)],
        Commit::Answered(rules) => rules
            .iter()
            .filter_map(|(rule, answer)| match answer {
                Answer::Failed(said) => Some(failed(Some(rule), said)),
                Answer::Judged(_) => None,
            })
            .collect(),
    }
}

/// Returns a failure of the engine for each rule that the oracle says is acyclic at `commit` and for which the engine gives one pair twice, once in each order, which are one breach by 2.1 of `docs/spec/rules.md`.
pub(super) fn twice(commit: &str, said: &Commit, other: &Commit) -> Vec<Failed> {
    let by_engine = judged(other);
    judged(said)
        .into_iter()
        .filter(|(_, oracle)| oracle.acyclic)
        .filter_map(|(rule, oracle)| {
            let engine = by_engine.get(rule)?;
            (ordered(&engine.breaches, oracle).len() < engine.breaches.len()).then(|| Failed {
                side: Side::Engine,
                commit: commit.to_owned(),
                rule: Some(rule.clone()),
                said: "two findings are one breach once each pair's members are in the order of 2.1 of `docs/spec/rules.md`".to_owned(),
            })
        })
        .collect()
}

/// Returns the first explanation that explains, at a commit of `common` where the oracle says that its rule is acyclic, the pair that an explanation before it explains in the other order, with that commit: one breach explained twice, by 2.1 of `docs/spec/rules.md`.
pub(super) fn explained_twice(
    common: &[(&String, &Commit, &Commit)],
    explanations: &[Explanation],
) -> Option<(String, Explanation)> {
    for (commit, said, _) in common {
        for (rule, _) in judged(said)
            .into_iter()
            .filter(|(_, oracle)| oracle.acyclic)
        {
            let mut seen = BTreeSet::new();
            let pairs = explanations.iter().filter(|given| {
                given.rule == **rule
                    && given
                        .commit
                        .as_deref()
                        .is_none_or(|at| at == commit.as_str())
            });
            for given in pairs {
                let Some(names) = &given.fingerprint else {
                    continue;
                };
                let mut names = names.clone();
                names.sort();
                if !seen.insert((names, given.commit.clone())) {
                    return Some(((*commit).clone(), given.clone()));
                }
            }
        }
    }
    None
}

/// Returns the rules' answers at a commit that the side did not fail at.
pub(super) fn judged(answered: &Commit) -> BTreeMap<&String, &Judged> {
    match answered {
        Commit::Failed(_) => BTreeMap::new(),
        Commit::Answered(rules) => rules
            .iter()
            .filter_map(|(rule, answer)| match answer {
                Answer::Judged(judged) => Some((rule, judged)),
                Answer::Failed(_) => None,
            })
            .collect(),
    }
}
