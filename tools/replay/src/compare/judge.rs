// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparison: the engine's answers against the oracle's, commit by commit over the oracle's commits, and rule by rule.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;

use super::outcome::{Comparison, Difference, Explained, Failed, Failure, Outcome, Side};
use crate::explained::Explanation;
use crate::{Answer, Answers, Commit, Judged};

/// A place of the comparison: a commit, a rule's id, a fingerprint or none for the rule as a whole, and whether the oracle says at that commit that the rule is acyclic.
#[derive(Clone, Copy)]
struct Place<'a> {
    /// The commit.
    commit: &'a str,
    /// The rule's id.
    rule: &'a str,
    /// The breach's fingerprint, or none for the rule as a whole; an acyclic rule's pair in order.
    fingerprint: Option<&'a Vec<String>>,
    /// Whether the oracle says at the commit that the rule is acyclic, so that an explanation's pair is read in order there.
    acyclic: bool,
}

/// The explanations, with which of them the comparison has used, and which have named a place that no explanation covers.
struct Explanations<'a> {
    /// Each explanation, in the order given.
    given: &'a [Explanation],
    /// Whether each has covered something.
    used: Vec<bool>,
    /// Whether each has named a place that no explanation covers.
    overreached: Vec<bool>,
}

impl<'a> Explanations<'a> {
    /// Returns the explanations of `given`, none of them used.
    fn of(given: &'a [Explanation]) -> Self {
        Self {
            given,
            used: vec![false; given.len()],
            overreached: vec![false; given.len()],
        }
    }

    /// Returns whether `given` names `place`, at its commit for `at` given and at every commit for none; its pair is read in order where the oracle says the rule is acyclic at that commit, and as given elsewhere.
    fn names(given: &Explanation, place: Place<'_>, at: Option<&str>) -> bool {
        let pair = given.fingerprint.as_ref().map(|names| {
            let mut names = names.clone();
            if place.acyclic {
                names.sort();
            }
            names
        });
        given.rule == place.rule
            && pair.as_ref() == place.fingerprint
            && given.commit.as_deref() == at
            && at.is_none_or(|at| at == place.commit)
    }

    /// Returns the reason of the explanation that covers `place`, and marks it used: one of that commit before one of every commit.
    fn cover(&mut self, place: Place<'_>) -> Option<String> {
        let found = self
            .given
            .iter()
            .position(|given| Self::names(given, place, Some(place.commit)))
            .or_else(|| {
                self.given
                    .iter()
                    .position(|given| Self::names(given, place, None))
            })?;
        if let Some(used) = self.used.get_mut(found) {
            *used = true;
        }
        self.given.get(found).map(|given| given.reason.clone())
    }

    /// Marks each explanation that names `place`, where no explanation covers anything.
    fn refuse(&mut self, place: Place<'_>) {
        for (given, overreached) in self.given.iter().zip(&mut self.overreached) {
            if Self::names(given, place, Some(place.commit)) || Self::names(given, place, None) {
                *overreached = true;
            }
        }
    }

    /// Returns the difference that each explanation is: one that named a place that no explanation covers, and one that covered nothing.
    fn differences(&self) -> Vec<Difference> {
        self.given
            .iter()
            .zip(self.used.iter().zip(&self.overreached))
            .filter_map(|(given, (used, overreached))| {
                if *overreached {
                    Some(Difference::Overreach(given.clone()))
                } else if *used {
                    None
                } else {
                    Some(Difference::Unused(given.clone()))
                }
            })
            .collect()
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

/// Returns `breaches`, each pair in the order of its names when `oracle`, the oracle's answer for the rule, says that the rule is acyclic.
fn ordered(breaches: &BTreeSet<Vec<String>>, oracle: &Judged) -> BTreeSet<Vec<String>> {
    breaches
        .iter()
        .map(|names| {
            let mut names = names.clone();
            if oracle.acyclic {
                names.sort();
            }
            names
        })
        .collect()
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
    /// Puts in `self` what is found where the engine says more than the oracle at `place`: an explained extra, or `unexplained`.
    fn extra(
        &mut self,
        place: Place<'_>,
        explanations: &mut Explanations<'_>,
        unexplained: Difference,
    ) {
        match explanations.cover(place) {
            Some(reason) => self.explained.push(Explained {
                commit: place.commit.to_owned(),
                rule: place.rule.to_owned(),
                fingerprint: place.fingerprint.cloned(),
                reason,
            }),
            None => self.differences.push(unexplained),
        }
    }

    /// Puts in `self` what is found where the engine says less than the oracle at `place`, or a side did not judge: `unexplained`, whatever any explanation says, and each explanation that names the place overreaches.
    fn less(
        &mut self,
        place: Place<'_>,
        explanations: &mut Explanations<'_>,
        unexplained: Difference,
    ) {
        explanations.refuse(place);
        self.differences.push(unexplained);
    }

    /// Puts in `self` what the two answers for `rule` at `commit` differ by.
    fn rule(
        &mut self,
        (commit, rule): (&str, &str),
        (oracle, engine): (&Judged, &Judged),
        explanations: &mut Explanations<'_>,
    ) {
        let (owned_commit, owned_rule) = (commit.to_owned(), rule.to_owned());
        let whole = Place {
            commit,
            rule,
            fingerprint: None,
            acyclic: oracle.acyclic,
        };
        let unjudged = Difference::NotJudged {
            commit: owned_commit.clone(),
            rule: owned_rule.clone(),
            oracle: oracle.verdict,
            engine: engine.verdict,
        };
        match (
            oracle.verdict == Verdict::NotJudged,
            engine.verdict == Verdict::NotJudged,
        ) {
            (true, true) => return,
            (true, false) => {
                self.extra(whole, explanations, unjudged);
                return;
            }
            (false, true) => {
                self.less(whole, explanations, unjudged);
                return;
            }
            (false, false) => {}
        }
        let engine_breaches = ordered(&engine.breaches, oracle);
        for fingerprint in oracle.breaches.difference(&engine_breaches) {
            let missing = Difference::MissingBreach {
                commit: owned_commit.clone(),
                rule: owned_rule.clone(),
                fingerprint: fingerprint.clone(),
            };
            let at = Place {
                fingerprint: Some(fingerprint),
                ..whole
            };
            self.less(at, explanations, missing);
        }
        let extras: Vec<&Vec<String>> = engine_breaches.difference(&oracle.breaches).collect();
        for fingerprint in &extras {
            let unexplained = Difference::ExtraBreach {
                commit: owned_commit.clone(),
                rule: owned_rule.clone(),
                fingerprint: (*fingerprint).clone(),
            };
            let at = Place {
                fingerprint: Some(fingerprint),
                ..whole
            };
            self.extra(at, explanations, unexplained);
        }
        let differs = Difference::Verdict {
            commit: owned_commit,
            rule: owned_rule,
            oracle: oracle.verdict,
            engine: engine.verdict,
        };
        match strength(engine.verdict).cmp(&strength(oracle.verdict)) {
            std::cmp::Ordering::Less => self.less(whole, explanations, differs),
            std::cmp::Ordering::Greater if extras.is_empty() => {
                self.extra(whole, explanations, differs);
            }
            std::cmp::Ordering::Greater | std::cmp::Ordering::Equal => {}
        }
    }

    /// Puts in `self` what the engine's answers at `commit` differ from the oracle's by, rule by rule, and returns how many rules were compared.
    fn commit(
        &mut self,
        commit: &str,
        (said, other): (&Commit, &Commit),
        explanations: &mut Explanations<'_>,
    ) -> usize {
        let (by_oracle, by_engine) = (judged(said), judged(other));
        let ids: BTreeSet<&&String> = by_oracle.keys().chain(by_engine.keys()).collect();
        for id in &ids {
            let (owned_commit, owned_rule) = (commit.to_owned(), (**id).clone());
            let whole = Place {
                commit,
                rule: id.as_str(),
                fingerprint: None,
                acyclic: false,
            };
            match (by_oracle.get(*id), by_engine.get(*id)) {
                (Some(one), Some(two)) => {
                    self.rule((commit, id.as_str()), (one, two), explanations);
                }
                (Some(_), None) => self.less(
                    whole,
                    explanations,
                    Difference::MissingRule {
                        commit: owned_commit,
                        rule: owned_rule,
                    },
                ),
                (None, Some(two)) if two.verdict == Verdict::NotJudged => {
                    self.less(
                        whole,
                        explanations,
                        Difference::ExtraRule {
                            commit: owned_commit,
                            rule: owned_rule,
                        },
                    );
                }
                (None, Some(_) | None) => self.extra(
                    whole,
                    explanations,
                    Difference::ExtraRule {
                        commit: owned_commit,
                        rule: owned_rule,
                    },
                ),
            }
        }
        ids.len()
    }
}

/// Returns each failure of `side` at `commit`: at the commit itself, or on a rule of it.
fn failures(side: Side, commit: &str, answered: &Commit) -> Vec<Failed> {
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
fn twice(commit: &str, said: &Commit, other: &Commit) -> Vec<Failed> {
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
fn explained_twice(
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

/// Compares the engine's answers with the oracle's over the oracle's commits, each explanation covering only what the engine says beyond the oracle.
///
/// A superset is the engine saying more, never less. An explanation covers
/// only an extra of the engine's: a breach that the oracle lacks, a verdict
/// that says more broken than the oracle's with no such breach to account
/// for it, or a rule that the oracle does not answer and that the engine
/// judges, or judges where the oracle did not. A rule that neither side
/// judged is equal there. Where the engine says less, a commit, a rule or a
/// breach of the oracle's that it lacks, a verdict that says less broken, or
/// no verdict where the oracle has one, the difference is unexplained, and
/// an explanation that names it is a difference too. An explanation that
/// covers nothing is a difference. A commit that the engine alone answers
/// changes no outcome.
/// The outcome is unexplained when a difference is left, an explained
/// superset when an explanation covered something, and equal otherwise.
///
/// # Errors
///
/// [`Failure::NothingCompared`] when the oracle gives no rule a verdict at a
/// commit that both sides answer, whatever the explanations say: no commit
/// is answered by both, or the oracle judges no rule at any of them; and
/// [`Failure::Failed`] when either side failed at any commit, or on a rule
/// of one, whether or not the other side answers it, or when the engine
/// gives one breach of an acyclic rule twice, once in each order; and
/// [`Failure::ExplainedTwice`] when two explanations explain one pair of a
/// rule, each in one order, at a commit where the oracle says that the rule
/// is acyclic. An explanation's pair is read in order only at such a commit.
pub fn compare(
    oracle: &Answers,
    engine: &Answers,
    explanations: &[Explanation],
) -> Result<Comparison, Failure> {
    let sides = [(Side::Oracle, oracle), (Side::Engine, engine)];
    let failed: Vec<Failed> = sides
        .iter()
        .flat_map(|(side, answers)| {
            answers
                .iter()
                .flat_map(|(commit, said)| failures(*side, commit, said))
        })
        .collect();
    if !failed.is_empty() {
        return Err(Failure::Failed(failed));
    }
    let common: Vec<(&String, &Commit, &Commit)> = oracle
        .iter()
        .filter_map(|(commit, said)| engine.get(commit).map(|other| (commit, said, other)))
        .collect();
    let verdict = |said: &Commit| {
        judged(said)
            .values()
            .any(|rule| rule.verdict != Verdict::NotJudged)
    };
    if !common.iter().any(|(_, said, _)| verdict(said)) {
        return Err(Failure::NothingCompared);
    }
    let twice: Vec<Failed> = common
        .iter()
        .flat_map(|(commit, said, other)| twice(commit, said, other))
        .collect();
    if !twice.is_empty() {
        return Err(Failure::Failed(twice));
    }
    if let Some((commit, given)) = explained_twice(&common, explanations) {
        return Err(Failure::ExplainedTwice { commit, given });
    }
    let mut explained = Explanations::of(explanations);
    let mut found = Found::default();
    let (mut commits, mut rules) = (0, 0);
    for (commit, said) in oracle {
        let Some(other) = engine.get(commit) else {
            let missing = Difference::MissingCommit {
                commit: commit.clone(),
            };
            found.differences.push(missing);
            continue;
        };
        commits += 1;
        rules += found.commit(commit, (said, other), &mut explained);
    }
    found.differences.extend(explained.differences());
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
        commits,
        rules,
        oracle_alone: alone(oracle, engine),
        engine_alone: alone(engine, oracle),
    })
}
