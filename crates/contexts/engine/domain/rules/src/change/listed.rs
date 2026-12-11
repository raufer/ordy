// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of a rule that is no acyclic rule at the grain of files, each listed as the judgment finds it, and counted by their standing against every graph of the base (7.2, 7.6 and 7.13 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Base, Certainty, Graph, Head, Unbound};

use super::whole::{Counted, Handle, Standing, Which};
use crate::breach::{Breach, Identity};
use crate::compare::{Across, Causes, Certainties, State, certainties};
use crate::judge::judge_all;
use crate::rule::Rule;
use crate::verdict::Judgment;

/// One rule's breaches, listed.
pub(super) struct Listed {
    /// What the rule counts.
    pub(super) standing: Standing,
    /// The head's breaches, in the order of their fingerprints, each with
    /// its state.
    head: Vec<(Breach<Head>, State)>,
    /// The base's breaches that the head pays, each once, in the order of
    /// their fingerprints.
    paid: Vec<Identity>,
}

/// Returns the base's breaches that the head, whose breaches are
/// `on_head`, pays over each of `bases`, each a judgment with how its
/// graph is paired with the head's: each identity once, certain where some
/// graph holds it as a certain breach (7.13).
fn paid<'j>(
    on_head: &Certainties<'_>,
    bases: &[(&'j Judgment<Base>, Across<'_>)],
) -> BTreeMap<&'j Identity, Certainty> {
    let mut paid: BTreeMap<&Identity, Certainty> = BTreeMap::new();
    for (judgment, across) in bases {
        for breach in &judgment.breaches {
            if across.pays(on_head, breach) {
                let certainty = paid.entry(&breach.identity).or_insert(breach.certainty);
                *certainty = (*certainty).min(breach.certainty);
            }
        }
    }
    paid
}

impl Listed {
    /// Returns each of `rules` judged on `head` and on each graph of its
    /// base, paired with it as `across` says.
    pub(super) fn all(
        head: &Graph<'_, Head>,
        across: &[Across<'_>],
        rules: &[Rule],
    ) -> Vec<Result<Self, Unbound>> {
        if rules.is_empty() {
            return Vec::new();
        }
        let on_bases: Vec<Vec<Result<Judgment<Base>, Unbound>>> = across
            .iter()
            .map(|across| judge_all(&across.aligned.base(), rules))
            .collect();
        judge_all(head, rules)
            .into_iter()
            .enumerate()
            .map(|(at, judgment)| {
                let of_rule = on_bases.iter().map(|on_base| {
                    let judged = on_base.get(at).unwrap_or(&Err(Unbound));
                    judged.as_ref().map_err(|unbound| *unbound)
                });
                let bases = of_rule.collect::<Result<Vec<_>, Unbound>>()?;
                let bases: Vec<_> = bases.into_iter().zip(across.iter().copied()).collect();
                Ok(Self::of(judgment?, &bases))
            })
            .collect()
    }

    /// Returns the breaches of `judgment`, a rule's on the head, against
    /// the rule's on each graph of `bases`.
    fn of(judgment: Judgment<Head>, bases: &[(&Judgment<Base>, Across<'_>)]) -> Self {
        let on_bases: Vec<Certainties<'_>> = bases
            .iter()
            .map(|(judged, _)| certainties(judged))
            .collect();
        let mut standing = Standing {
            verdict: judgment.verdict,
            new: Counted::default(),
            owed: Counted::default(),
            paid: Counted::default(),
        };
        let paid = paid(&certainties(&judgment), bases);
        for certainty in paid.values() {
            standing.paid.add(*certainty, 1);
        }
        let mut paid: Vec<Identity> = paid.into_keys().cloned().collect();
        paid.sort_by(|one, other| one.fingerprint().cmp(&other.fingerprint()));
        let mut head: Vec<(Breach<Head>, State)> = judgment
            .breaches
            .into_iter()
            .map(|breach| {
                let mut pairs = bases.iter().zip(&on_bases);
                let owed = pairs.any(|((_, across), on_base)| across.owes(on_base, &breach));
                (breach, if owed { State::Owed } else { State::New })
            })
            .collect();
        head.sort_by(|(one, _), (other, _)| {
            one.identity
                .fingerprint()
                .cmp(&other.identity.fingerprint())
        });
        for (breach, state) in &head {
            standing.of(*state).add(breach.certainty, 1);
        }
        Self {
            standing,
            head,
            paid,
        }
    }

    /// Returns each breach of `state`, with a handle of it, of the rule at
    /// `at`.
    fn handles(&self, at: usize, state: State) -> impl Iterator<Item = (&Breach<Head>, Handle)> {
        let each = self.head.iter().enumerate();
        each.filter(move |(_, (_, held))| *held == state)
            .map(move |(place, (breach, _))| {
                let handle = Handle {
                    rule: at,
                    breach: Which::At(place),
                    certainty: breach.certainty,
                    state,
                };
                (breach, handle)
            })
    }

    /// Returns the leads of `rule`, at `at` of its rule set: each new
    /// breach one route of whose proof is one import that the head adds
    /// against every one of `causes`, or the first new breach.
    pub(super) fn leads(
        &self,
        (at, rule): (usize, &Rule),
        causes: &mut [Causes<'_>],
    ) -> Vec<Handle> {
        if self.standing.new.total() == 0 {
            return Vec::new();
        }
        let mut read = |certainty| -> Vec<_> {
            causes
                .iter_mut()
                .map(|cause| cause.read(rule, certainty))
                .collect()
        };
        let reads = [read(Certainty::Certain), read(Certainty::Possible)];
        let added = |breach: &Breach<Head>| {
            let [certain, possible] = &reads;
            let read = match breach.certainty {
                Certainty::Certain => certain,
                Certainty::Possible => possible,
            };
            breach.proof.routes().any(|route| match route {
                [hop] => causes
                    .iter()
                    .zip(read)
                    .all(|(cause, read)| cause.adds(read, hop)),
                _ => false,
            })
        };
        let mut leads: Vec<Handle> = self
            .handles(at, State::New)
            .filter(|(breach, _)| added(breach))
            .map(|(_, handle)| handle)
            .collect();
        if leads.is_empty() {
            let mut new = self.handles(at, State::New).map(|(_, handle)| handle);
            let first = new.next();
            let certain = first
                .into_iter()
                .chain(new)
                .find(|handle| handle.certainty == Certainty::Certain);
            leads.extend(certain.or(first));
        }
        leads.sort_by_key(|handle| handle.certainty);
        leads
    }

    /// Returns the first `many` owed breaches, of the rule at `at`.
    pub(super) fn owed(&self, at: usize, many: usize) -> Vec<Handle> {
        let owed = self.handles(at, State::Owed).take(many);
        owed.map(|(_, handle)| handle).collect()
    }

    /// Returns the first `many` breaches of the base that the head pays.
    pub(super) fn paid(&self, many: usize) -> Vec<Identity> {
        self.paid.iter().take(many).cloned().collect()
    }

    /// Returns the breach of `handle`.
    pub(super) fn built(&self, handle: Handle) -> Option<Breach<Head>> {
        match handle.breach {
            Which::At(place) => self.head.get(place).map(|(breach, _)| breach.clone()),
            Which::Pair(_, _) => None,
        }
    }
}
