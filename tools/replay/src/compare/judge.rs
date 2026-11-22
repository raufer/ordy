// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparison: the engine's answers against the oracle's, rule by rule, on the commits that both answer for.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;

use super::outcome::{Comparison, Difference, Explained, Failed, Failure, Outcome, Side};
use crate::explained::Explanation;
use crate::{Answer, Answers, Commit, Judged};

/// The explanations, with which of them the comparison has used.
struct Explanations<'a> {
    /// Each explanation, in the order given.
    given: &'a [Explanation],
    /// Whether each has covered something.
    used: Vec<bool>,
}

impl Explanations<'_> {
    /// Returns the reason of the explanation that covers `fingerprint` of `rule` at `commit`, or the rule as a whole for none, and marks it used: one for that commit before one for every commit.
    fn cover(
        &mut self,
        commit: &str,
        rule: &str,
        fingerprint: Option<&Vec<String>>,
    ) -> Option<String> {
        let fits = |given: &Explanation, at: Option<&str>| {
            given.rule == rule
                && given.fingerprint.as_ref() == fingerprint
                && given.commit.as_deref() == at
        };
        let found = self
            .given
            .iter()
            .position(|given| fits(given, Some(commit)))
            .or_else(|| self.given.iter().position(|given| fits(given, None)))?;
        if let Some(used) = self.used.get_mut(found) {
            *used = true;
        }
        self.given.get(found).map(|given| given.reason.clone())
    }
}

/// How much a verdict says is broken: kept least, broken most.
const fn strength(verdict: Verdict) -> u8 {
    match verdict {
        Verdict::Kept | Verdict::NotJudged => 0,
        Verdict::PossiblyBroken => 1,
        Verdict::Broken => 2,
    }
}

/// What the comparison has found so far.
#[derive(Default)]
struct Found {
    /// Each difference that no explanation covers.
    differences: Vec<Difference>,
    /// Each extra that an explanation covers.
    explained: Vec<Explained>,
}

impl Found {
    /// Puts in `self` what is found when the engine adds `fingerprint`, or the rule as a whole for none, beyond the oracle: an explained extra, or `unexplained`.
    fn extra(
        &mut self,
        (commit, rule): (&str, &str),
        fingerprint: Option<&Vec<String>>,
        explanations: &mut Explanations<'_>,
        unexplained: Difference,
    ) {
        match explanations.cover(commit, rule, fingerprint) {
            Some(reason) => self.explained.push(Explained {
                commit: commit.to_owned(),
                rule: rule.to_owned(),
                fingerprint: fingerprint.cloned(),
                reason,
            }),
            None => self.differences.push(unexplained),
        }
    }

    /// Puts in `self` what the two answers for `rule` at `commit` differ by.
    fn rule(
        &mut self,
        (commit, rule): (&str, &str),
        (oracle, engine): (&Judged, &Judged),
        explanations: &mut Explanations<'_>,
    ) {
        let (owned_commit, owned_rule) = (commit.to_owned(), rule.to_owned());
        if oracle.verdict == Verdict::NotJudged || engine.verdict == Verdict::NotJudged {
            let unjudged = Difference::NotJudged {
                commit: owned_commit,
                rule: owned_rule,
                oracle: oracle.verdict,
                engine: engine.verdict,
            };
            self.extra((commit, rule), None, explanations, unjudged);
            return;
        }
        for fingerprint in oracle.breaches.difference(&engine.breaches) {
            self.differences.push(Difference::MissingBreach {
                commit: owned_commit.clone(),
                rule: owned_rule.clone(),
                fingerprint: fingerprint.clone(),
            });
        }
        let extras: Vec<&Vec<String>> = engine.breaches.difference(&oracle.breaches).collect();
        for fingerprint in &extras {
            let unexplained = Difference::ExtraBreach {
                commit: owned_commit.clone(),
                rule: owned_rule.clone(),
                fingerprint: (*fingerprint).clone(),
            };
            self.extra((commit, rule), Some(fingerprint), explanations, unexplained);
        }
        let accounted = strength(engine.verdict) > strength(oracle.verdict) && !extras.is_empty();
        if oracle.verdict != engine.verdict && !accounted {
            let differs = Difference::Verdict {
                commit: owned_commit,
                rule: owned_rule,
                oracle: oracle.verdict,
                engine: engine.verdict,
            };
            self.extra((commit, rule), None, explanations, differs);
        }
    }
}

/// Returns each failure of either side at `commit`: at the commit itself, or on a rule of it.
fn failures(commit: &str, sides: [(Side, &Commit); 2]) -> Vec<Failed> {
    let mut found = Vec::new();
    for (side, answered) in sides {
        let failed = |rule: Option<&String>, said: &String| Failed {
            side,
            commit: commit.to_owned(),
            rule: rule.cloned(),
            said: said.clone(),
        };
        match answered {
            Commit::Failed(said) => found.push(failed(None, said)),
            Commit::Answered(rules) => {
                found.extend(rules.iter().filter_map(|(rule, answer)| match answer {
                    Answer::Failed(said) => Some(failed(Some(rule), said)),
                    Answer::Judged(_) => None,
                }));
            }
        }
    }
    found
}

/// Returns the rules' answers at a commit that neither side failed at.
fn judged(answered: &Commit) -> BTreeMap<&String, &Judged> {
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

/// Compares the engine's answers with the oracle's on the commits that both answer for, each explanation covering what the engine finds beyond the oracle.
///
/// At each commit, each rule that either side answers for is compared:
/// a rule that the engine lacks is a difference; one that the oracle lacks,
/// or that either side did not judge, is a difference unless an explanation
/// covers the rule as a whole. Each breach of the oracle's that the engine
/// lacks is a difference; each breach of the engine's beyond the oracle's
/// is one unless an explanation covers it. A verdict that differs is a
/// difference too, unless the engine's says more and is accounted for by a
/// breach that the engine adds. An explanation that covers nothing is a
/// difference. The outcome is unexplained when a difference is left,
/// an explained superset when an explanation covered something, and equal
/// otherwise.
///
/// # Errors
///
/// [`Failure::NothingCompared`] when the two sides share no commit, and
/// [`Failure::Failed`] when either side failed at a commit that both answer
/// for, or on a rule of it: a comparison that compared nothing, or that
/// compared a side that failed, is never a pass.
pub fn compare(
    oracle: &Answers,
    engine: &Answers,
    explanations: &[Explanation],
) -> Result<Comparison, Failure> {
    let common: Vec<(&String, &Commit, &Commit)> = oracle
        .iter()
        .filter_map(|(commit, said)| engine.get(commit).map(|other| (commit, said, other)))
        .collect();
    if common.is_empty() {
        return Err(Failure::NothingCompared);
    }
    let failed: Vec<Failed> = common
        .iter()
        .flat_map(|(commit, said, other)| {
            failures(commit, [(Side::Oracle, said), (Side::Engine, other)])
        })
        .collect();
    if !failed.is_empty() {
        return Err(Failure::Failed(failed));
    }
    let mut explained = Explanations {
        given: explanations,
        used: vec![false; explanations.len()],
    };
    let mut found = Found::default();
    let mut rules = 0;
    for (commit, said, other) in &common {
        let (by_oracle, by_engine) = (judged(said), judged(other));
        let ids: BTreeSet<&&String> = by_oracle.keys().chain(by_engine.keys()).collect();
        rules += ids.len();
        for id in ids {
            let at = (commit.as_str(), id.as_str());
            let (owned_commit, owned_rule) = ((*commit).clone(), (*id).clone());
            match (by_oracle.get(id), by_engine.get(id)) {
                (Some(one), Some(two)) => found.rule(at, (one, two), &mut explained),
                (Some(_), None) => found.differences.push(Difference::MissingRule {
                    commit: owned_commit,
                    rule: owned_rule,
                }),
                (None, Some(_) | None) => {
                    let extra = Difference::ExtraRule {
                        commit: owned_commit,
                        rule: owned_rule,
                    };
                    found.extra(at, None, &mut explained, extra);
                }
            }
        }
    }
    let unused = explanations
        .iter()
        .zip(&explained.used)
        .filter(|(_, used)| !**used);
    found
        .differences
        .extend(unused.map(|(given, _)| Difference::Unused(given.clone())));
    let outcome = if !found.differences.is_empty() {
        Outcome::Unexplained {
            differences: found.differences,
            explained: found.explained,
        }
    } else if found.explained.is_empty() {
        Outcome::Equal
    } else {
        Outcome::ExplainedSuperset {
            explained: found.explained,
        }
    };
    let alone = |one: &Answers, other: &Answers| {
        one.keys()
            .filter(|commit| !other.contains_key(*commit))
            .count()
    };
    Ok(Comparison {
        outcome,
        commits: common.len(),
        rules,
        oracle_alone: alone(oracle, engine),
        engine_alone: alone(engine, oracle),
    })
}
