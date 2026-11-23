// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparison: the engine's answers against the oracle's, commit by commit over the oracle's commits, and rule by rule.

use std::collections::BTreeSet;

use formats::Verdict;

use super::explanations::{Explanations, Place};
use super::grain::apart;
use super::outcome::{Comparison, Difference, Explained, Failed, Failure, Outcome, Side};
use super::sides::{acyclic, explained_twice, failures, judged, unfit};
use crate::explained::Explanation;
use crate::{Answers, Commit, Judged, Proof};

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
    /// How many rules were compared, counted once at each commit.
    rules: usize,
    /// How many breaches the oracle finds at the commits compared.
    of_oracle: usize,
    /// How many findings the engine holds at the commits compared.
    of_engine: usize,
    /// The id of each rule that the oracle says is acyclic at some commit: at a commit where the oracle does not answer such a rule, it is still acyclic.
    acyclic: BTreeSet<String>,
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
        let adds = self.breaches(whole, (oracle, engine), explanations);
        let differs = Difference::Verdict {
            commit: owned_commit,
            rule: owned_rule,
            oracle: oracle.verdict,
            engine: engine.verdict,
        };
        match strength(engine.verdict).cmp(&strength(oracle.verdict)) {
            std::cmp::Ordering::Less => self.less(whole, explanations, differs),
            std::cmp::Ordering::Greater if !adds => {
                self.extra(whole, explanations, differs);
            }
            std::cmp::Ordering::Greater | std::cmp::Ordering::Equal => {}
        }
    }

    /// Puts in `self` what the breaches of the two answers for the rule of `whole` differ by, at the oracle's own grain, and returns whether the engine adds a breach that the oracle lacks.
    fn breaches(
        &mut self,
        whole: Place<'_>,
        (oracle, engine): (&Judged, &Judged),
        explanations: &mut Explanations<'_>,
    ) -> bool {
        let apart = apart((whole.commit, whole.rule), oracle, engine);
        for (fingerprint, difference) in apart.less {
            let at = Place {
                fingerprint: Some(&fingerprint),
                ..whole
            };
            self.less(at, explanations, difference);
        }
        for (fingerprint, difference) in apart.more {
            let at = Place {
                fingerprint: Some(&fingerprint),
                ..whole
            };
            self.extra(at, explanations, difference);
        }
        apart.adds
    }

    /// Puts in `self` each finding of `engine`, the engine's answer for the rule of `whole`, whose chain is no chain between its two names: it proves nothing, whatever the oracle says of the rule, and no explanation covers it.
    fn chains(&mut self, whole: Place<'_>, engine: &Judged, explanations: &mut Explanations<'_>) {
        let broken = engine.proofs.iter();
        for (finding, _) in broken.filter(|(_, proofs)| proofs.contains(&Proof::Broken)) {
            let at = Place {
                fingerprint: Some(finding),
                ..whole
            };
            let unproved = Difference::BrokenChain {
                commit: whole.commit.to_owned(),
                rule: whole.rule.to_owned(),
                fingerprint: finding.clone(),
            };
            self.less(at, explanations, unproved);
        }
    }

    /// Puts in `self` what the engine's answers at `commit` differ from the oracle's by, rule by rule, and counts what was compared there: the rules, the oracle's breaches and the engine's findings.
    fn commit(
        &mut self,
        commit: &str,
        (said, other): (&Commit, &Commit),
        explanations: &mut Explanations<'_>,
    ) {
        let (by_oracle, by_engine) = (judged(said), judged(other));
        let ids: BTreeSet<&&String> = by_oracle.keys().chain(by_engine.keys()).collect();
        self.rules += ids.len();
        self.of_oracle += by_oracle
            .values()
            .map(|rule| rule.breaches.len())
            .sum::<usize>();
        self.of_engine += by_engine
            .values()
            .map(|rule| rule.breaches.len())
            .sum::<usize>();
        for id in &ids {
            let (owned_commit, owned_rule) = (commit.to_owned(), (**id).clone());
            let whole = Place {
                commit,
                rule: id.as_str(),
                fingerprint: None,
                acyclic: false,
            };
            let said = by_oracle.get(*id);
            let acyclic =
                said.map_or_else(|| self.acyclic.contains(id.as_str()), |one| one.acyclic);
            if let Some(found) = by_engine.get(*id)
                && !acyclic
            {
                self.chains(whole, found, explanations);
            }
            match (said, by_engine.get(*id)) {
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
/// changes no outcome. A rule's breaches are held at the oracle's own
/// grain, as 8.11 to 8.18 of `docs/spec/record.md` state: a pair of the
/// oracle's with no finding under it, a direct import of the oracle's
/// that no finding has as its one hop and a shortest proof that is longer
/// or absent are where the engine says less, and so is a chain that is
/// not valid, of any rule that the engine judges and the oracle does not
/// say is acyclic, there or, where it does not answer the rule, at any
/// commit; a finding that stands under no pair, a direct import that the
/// oracle does not list and a shortest proof that is shorter are where it
/// says more; an acyclic rule's pairs are compared exactly.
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
/// gives one breach of an acyclic rule twice, once in each order, or names
/// a finding's member by a unit's name in a rule whose direct imports the
/// oracle lists; and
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
    let unfit = unfit(&common);
    if !unfit.is_empty() {
        return Err(Failure::Failed(unfit));
    }
    if let Some((commit, given)) = explained_twice(&common, explanations) {
        return Err(Failure::ExplainedTwice { commit, given });
    }
    let mut explained = Explanations::of(explanations);
    let mut found = Found {
        acyclic: acyclic(oracle),
        ..Found::default()
    };
    let mut commits = 0;
    for (commit, said) in oracle {
        let Some(other) = engine.get(commit) else {
            let missing = Difference::MissingCommit {
                commit: commit.clone(),
            };
            found.differences.push(missing);
            continue;
        };
        commits += 1;
        found.commit(commit, (said, other), &mut explained);
    }
    found.differences.extend(explained.differences());
    let (rules, breaches, findings) = (found.rules, found.of_oracle, found.of_engine);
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
        breaches,
        findings,
        oracle_alone: alone(oracle, engine),
        engine_alone: alone(engine, oracle),
    })
}
