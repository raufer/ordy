// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's breaches held at the oracle's own grain, as 8.11 to 8.18 of `docs/spec/record.md` state: a finding under each pair and each finding under a pair, the same direct imports, each chain valid, and the shortest proof of a pair as long on both sides; an acyclic rule's pairs exactly.

use std::collections::BTreeSet;

use super::outcome::Difference;
use crate::{Judged, Proof, under};

/// Returns `breaches`, each pair in the order of its names when `oracle`, the oracle's answer for the rule, says that the rule is acyclic.
pub(super) fn ordered(breaches: &BTreeSet<Vec<String>>, oracle: &Judged) -> BTreeSet<Vec<String>> {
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

/// A difference of a rule's breaches, after the fingerprint that names its place for an explanation.
pub(super) type Placed = (Vec<String>, Difference);

/// What the engine's breaches of one rule at one commit differ from the oracle's by.
pub(super) struct Apart {
    /// Each place where the engine says less, which no explanation covers.
    pub(super) less: Vec<Placed>,
    /// Each place where the engine says more, which an explanation may cover.
    pub(super) more: Vec<Placed>,
    /// Whether the engine finds a breach that the oracle lacks.
    pub(super) adds: bool,
}

/// Returns the import of `proof` when it is a direct import.
const fn direct(proof: &Proof) -> Option<&Vec<String>> {
    match proof {
        Proof::Direct(import) => Some(import),
        Proof::Chain(_) | Proof::Broken => None,
    }
}

/// The two answers for one rule at one commit, held against each other.
struct Held<'a> {
    /// The commit.
    commit: &'a str,
    /// The rule's id.
    rule: &'a str,
    /// The oracle's answer.
    oracle: &'a Judged,
    /// The engine's answer.
    engine: &'a Judged,
}

impl Held<'_> {
    /// Returns the commit and the rule, owned, for a difference.
    fn place(&self) -> (String, String) {
        (self.commit.to_owned(), self.rule.to_owned())
    }

    /// Returns whether a finding of the engine's stands under `pair`.
    fn answered(&self, pair: &[String]) -> bool {
        self.engine
            .breaches
            .iter()
            .any(|finding| under(finding, pair))
    }

    /// Returns whether `finding` stands under a pair of the oracle's.
    fn placed(&self, finding: &[String]) -> bool {
        self.oracle.breaches.iter().any(|pair| under(finding, pair))
    }

    /// Returns each direct import that the oracle lists and no finding has as its one hop, and each one hop of a finding under a pair that the oracle does not list.
    fn imports(&self) -> (Vec<Placed>, Vec<Placed>) {
        let of = |side: &'_ Judged| -> BTreeSet<Vec<String>> {
            let proofs = side.proofs.values().flatten();
            proofs.filter_map(direct).cloned().collect()
        };
        let (listed, found) = (of(self.oracle), of(self.engine));
        let mut lacking = Vec::new();
        for (pair, proofs) in &self.oracle.proofs {
            for import in proofs.iter().filter_map(direct) {
                if !found.contains(import) {
                    let (commit, rule) = self.place();
                    let (pair, import) = (pair.clone(), import.clone());
                    lacking.push((
                        import.clone(),
                        Difference::MissingImport {
                            commit,
                            rule,
                            pair,
                            import,
                        },
                    ));
                }
            }
        }
        let mut added = Vec::new();
        for (finding, proofs) in &self.engine.proofs {
            for import in proofs.iter().filter_map(direct) {
                if self.placed(finding) && !listed.contains(import) {
                    let (commit, rule) = self.place();
                    let (fingerprint, import) = (finding.clone(), import.clone());
                    added.push((
                        finding.clone(),
                        Difference::ExtraImport {
                            commit,
                            rule,
                            fingerprint,
                            import,
                        },
                    ));
                }
            }
        }
        (lacking, added)
    }

    /// Returns each finding whose chain is no chain between its two names.
    fn broken(&self) -> Vec<Placed> {
        let proofs = self.engine.proofs.iter();
        proofs
            .filter(|(_, proofs)| proofs.contains(&Proof::Broken))
            .map(|(finding, _)| {
                let (commit, rule) = self.place();
                let fingerprint = finding.clone();
                (
                    finding.clone(),
                    Difference::BrokenChain {
                        commit,
                        rule,
                        fingerprint,
                    },
                )
            })
            .collect()
    }

    /// Returns each pair that a finding stands under and whose shortest proof is not as long on both sides: longer in the engine's findings or absent there, and shorter there.
    fn lengths(&self) -> (Vec<Placed>, Vec<Placed>) {
        let (mut longer, mut shorter) = (Vec::new(), Vec::new());
        for (pair, proofs) in &self.oracle.proofs {
            let Some(listed) = proofs.iter().filter_map(Proof::length).min() else {
                continue;
            };
            if !self.answered(pair) {
                continue;
            }
            let under_it = self.engine.proofs.iter();
            let found = under_it
                .filter(|(finding, _)| under(finding, pair))
                .flat_map(|(_, proofs)| proofs.iter().filter_map(Proof::length))
                .min();
            let (commit, rule) = self.place();
            let differs = Difference::Length {
                commit,
                rule,
                pair: pair.clone(),
                oracle: listed,
                engine: found,
            };
            match found {
                Some(found) if found < listed => shorter.push((pair.clone(), differs)),
                Some(found) if found == listed => {}
                Some(_) | None => longer.push((pair.clone(), differs)),
            }
        }
        (longer, shorter)
    }
}

/// Returns what the breaches of `engine`, the engine's answer for the rule `rule` at `commit`, differ from those of `oracle`, the oracle's answer for it, by.
///
/// For an acyclic rule a pair and a finding are one breach when they are
/// the same two members, and no proof is read. For any other rule a pair
/// of the oracle's is answered by a finding that stands under it, and a
/// finding by a pair that it stands under; the direct imports that the two
/// sides list are the same; no finding's chain is broken; and the shortest
/// proof under each pair that the oracle proves is as long on both sides.
pub(super) fn apart((commit, rule): (&str, &str), oracle: &Judged, engine: &Judged) -> Apart {
    let held = Held {
        commit,
        rule,
        oracle,
        engine,
    };
    let findings = ordered(&engine.breaches, oracle);
    let missing = |fingerprint: &Vec<String>| {
        let (commit, rule) = held.place();
        let fingerprint = fingerprint.clone();
        (
            fingerprint.clone(),
            Difference::MissingBreach {
                commit,
                rule,
                fingerprint,
            },
        )
    };
    let extra = |fingerprint: &Vec<String>| {
        let (commit, rule) = held.place();
        let fingerprint = fingerprint.clone();
        (
            fingerprint.clone(),
            Difference::ExtraBreach {
                commit,
                rule,
                fingerprint,
            },
        )
    };
    if oracle.acyclic {
        let more: Vec<Placed> = findings.difference(&oracle.breaches).map(extra).collect();
        return Apart {
            less: oracle.breaches.difference(&findings).map(missing).collect(),
            adds: !more.is_empty(),
            more,
        };
    }
    let lacking = oracle.breaches.iter().filter(|pair| !held.answered(pair));
    let mut less: Vec<Placed> = lacking.map(missing).collect();
    let added = findings.iter().filter(|finding| !held.placed(finding));
    let mut more: Vec<Placed> = added.map(extra).collect();
    let adds = !more.is_empty();
    let (unlisted, unasked) = held.imports();
    let (longer, shorter) = held.lengths();
    less.extend(unlisted);
    less.extend(held.broken());
    less.extend(longer);
    more.extend(unasked);
    more.extend(shorter);
    Apart { less, more, adds }
}
