// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules judged on a head and on each graph of its base: each rule's verdict on the head and its counts, each breach of the head with its state and, where it is new, its cause, and the base's breaches that the head pays (section 7 of `docs/spec/rules.md`: 7.11 and 7.12 for the files that a move pairs, 7.13 for several bases).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Alignment, Base, Certainty, Graph, Head, Hop as Hopped, Unbound};
use rules::{
    DefaultRule, Identity, Judgment, Rule, State, Verdict as Judged, compare, findings, judge_all,
    undecided,
};

use super::answer::{Finding, IgnoredPath, Judgement, Paid, Split, Undecided, Verdict};
use crate::build::IgnoredAt;
use crate::question::{Sure, hop, word};

/// Why a rule that names the member in hand where none is given is judged
/// on no graph; no rule of a check is such a rule.
const UNBOUND: &str = "The rule names the member in hand, which a rule's own sets alone are given.";

/// What the rules of a check say of its head and its bases.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ruled {
    /// Each rule's judgement, in the order of the rules.
    pub(crate) rules: Vec<Judgement>,
    /// The new breaches, in the order of their codes and then their
    /// fingerprints.
    pub(crate) new: Vec<Finding>,
    /// The owed breaches, in the same order.
    pub(crate) owed: Vec<Finding>,
    /// The base's breaches that the head pays, in the same order.
    pub(crate) paid: Vec<Paid>,
}

/// The moves that take files of a base to the head's, each from a path of
/// the base to a path of the head (7.11 of `docs/spec/rules.md`).
pub(crate) type Moves = Vec<(String, String)>;

/// One breach of the head against every base: whether a base owes it, and
/// its cause against each base that does not.
#[derive(Default)]
struct Joined {
    /// Whether a base owes it.
    owed: bool,
    /// Its cause against each base, in the order of the bases.
    causes: Vec<Vec<Hopped<Head>>>,
}

impl Joined {
    /// Returns its cause, where no base owes it: each hop of its cause
    /// against the first base that its cause against every other base
    /// holds too (7.13); none where a base owes it.
    fn cause(&self) -> Option<Vec<Hopped<Head>>> {
        let (first, others) = self.causes.split_first()?;
        (!self.owed).then(|| {
            first
                .iter()
                .filter(|hop| others.iter().all(|cause| cause.contains(hop)))
                .copied()
                .collect()
        })
    }
}

/// Returns how surely a breach of `certainty` holds.
const fn sure(certainty: Certainty) -> Sure {
    match certainty {
        Certainty::Certain => Sure::Certain,
        Certainty::Possible => Sure::Possible,
    }
}

/// Returns the verdict of a judgment.
const fn verdict(judged: Judged) -> Verdict {
    match judged {
        Judged::Kept => Verdict::Kept,
        Judged::PossiblyBroken => Verdict::PossiblyBroken,
        Judged::Broken => Verdict::Broken,
    }
}

/// Returns the line that says what `identity` is, a breach that is new
/// where it has a `cause`.
fn message(identity: &Identity, cause: Option<&[Hopped<Head>]>) -> String {
    let [first, second] = identity.fingerprint();
    match identity {
        Identity::Acyclic { .. } if cause.is_some() => {
            format!("{first} and {second} now load each other at import.")
        }
        Identity::Acyclic { .. } => format!("{first} and {second} load each other at import."),
        Identity::Forbid { .. } => {
            format!("{first} imports {second}, which names nothing in the codebase.")
        }
    }
}

/// Returns the judgement of a rule judged on no graph, for `why`.
fn refused(rule: &Rule, why: String) -> Judgement {
    Judgement {
        id: rule.id.clone(),
        verdict: None,
        new: Split::default(),
        owed: Split::default(),
        paid: Split::default(),
        undecided: None,
        refused: Some(why),
    }
}

/// Returns each breach of the head, by its identity, joined over each of
/// `compared`, the comparisons of one rule with each base: owed where a
/// base owes it, and its cause against each base.
fn joined<'j>(compared: &[rules::Compared<'j>]) -> BTreeMap<&'j Identity, Joined> {
    let mut joined: BTreeMap<&Identity, Joined> = BTreeMap::new();
    for against in compared {
        for stated in &against.head {
            let breach = joined.entry(&stated.breach.identity).or_default();
            match stated.state {
                State::Owed => breach.owed = true,
                State::New => breach.causes.push(stated.cause.clone()),
            }
        }
    }
    joined
}

/// Returns the base's breaches that the head pays, over each of
/// `compared`: each identity once, certain where some base pays it as a
/// certain breach (7.13).
fn paid<'j>(compared: &[rules::Compared<'j>]) -> BTreeMap<&'j Identity, Certainty> {
    let mut paid: BTreeMap<&Identity, Certainty> = BTreeMap::new();
    for against in compared {
        for breach in &against.paid {
            let certainty = paid.entry(&breach.identity).or_insert(breach.certainty);
            if breach.certainty == Certainty::Certain {
                *certainty = Certainty::Certain;
            }
        }
    }
    paid
}

/// Returns the findings of `judgment`, the head's of `rule`, on `head`,
/// with their states as `joined` says, the rule's counts added to `judged`.
fn found(
    head: &Graph<'_, Head>,
    (rule, judgment): (&DefaultRule, &Judgment<Head>),
    joined: &BTreeMap<&Identity, Joined>,
    judged: &mut Judgement,
) -> Vec<Finding> {
    let by_print: BTreeMap<[&str; 2], (&Identity, &Joined)> = joined
        .iter()
        .map(|(identity, breach)| (identity.fingerprint(), (*identity, breach)))
        .collect();
    let certainties: BTreeMap<&Identity, Certainty> = judgment
        .breaches
        .iter()
        .map(|breach| (&breach.identity, breach.certainty))
        .collect();
    let mut found = Vec::new();
    for finding in findings(head, judgment) {
        let Some((identity, breach)) = by_print.get(&finding.fingerprint) else {
            continue;
        };
        let certainty = certainties
            .get(identity)
            .copied()
            .unwrap_or(Certainty::Certain);
        let cause = breach.cause();
        let new = cause.is_some();
        let split = if new {
            &mut judged.new
        } else {
            &mut judged.owed
        };
        *split = split.and(sure(certainty));
        let places: Option<Vec<usize>> = cause.as_ref().map(|cause| {
            let hops = finding.chain.iter().enumerate();
            hops.filter(|(_, hop)| cause.contains(hop))
                .map(|(place, _)| place)
                .collect()
        });
        let first = cause.as_ref().and_then(|cause| cause.first());
        let span = first.map_or_else(
            || {
                (
                    head.path(finding.span.file).unwrap_or_default().to_owned(),
                    finding.span.line.map(std::num::NonZeroU32::get),
                )
            },
            |first| {
                let first = hop(head, first);
                (first.file, first.line)
            },
        );
        found.push(Finding {
            code: rule.rule.id.clone(),
            sure: sure(certainty),
            new,
            message: message(identity, cause.as_deref()),
            span,
            chain: finding.chain.iter().map(|each| hop(head, each)).collect(),
            cause: places,
            why: rule.why.to_owned(),
            fix: rule.fix.to_owned(),
            fingerprint: finding.fingerprint.map(str::to_owned),
            ignored: None,
        });
    }
    found
}

/// Returns `finding` with the path at which the file of its missing part
/// would stand, the rule that ignores it and the fix that the program says
/// of such a breach, where it is a possible breach
/// of a missing name whose missing import `ignored` holds (2.63 of
/// `docs/spec/graph.md`); as it is otherwise.
fn at_an_ignored_path(mut finding: Finding, ignored: &[IgnoredAt]) -> Finding {
    let [hop] = finding.chain.as_slice() else {
        return finding;
    };
    let Some(name) = hop.imports.strip_prefix("missing:") else {
        return finding;
    };
    if finding.sure != Sure::Possible {
        return finding;
    }
    let held = ignored
        .iter()
        .find(|each| each.file == hop.file && each.name == name && word(each.loads) == hop.when);
    if let Some(each) = held {
        rules::AT_AN_IGNORED_PATH.clone_into(&mut finding.fix);
        finding.ignored = Some(IgnoredPath {
            path: each.at.clone(),
            file: each.by.file.clone(),
            line: each.by.line.get(),
        });
    }
    finding
}

/// Returns what `rules` say of `head` compared with each of `bases`, one
/// at least, each with the moves that take its files to the head's (7.11
/// and 7.12 of `docs/spec/rules.md`): a rule that holds missing names where 1.38 of
/// `docs/spec/rules.md` refuses them is judged on no graph, and says
/// where; each other rule is judged on the head and on each base, each
/// breach of the head new or owed, with its cause where it is new, and the
/// base's breaches that the head pays, as 7.13 there joins several bases;
/// and, of a rule whose second set holds missing names, the missing imports
/// that it leaves undecided, with the first of `outside`, the head's files
/// that install names; each finding of a missing import whose file would
/// stand at an ignored path with the rule that ignores it, as the second
/// of `outside` says.
pub(crate) fn ruled(
    head: &Graph<'_, Head>,
    bases: &[(Graph<'_, Base>, &Moves)],
    rules: &[DefaultRule],
    outside: (&[String], &[IgnoredAt]),
) -> Ruled {
    let (judged, misplaced): (Vec<&DefaultRule>, Vec<&DefaultRule>) = rules
        .iter()
        .partition(|rule| rule.rule.misplaced().is_none());
    let asked: Vec<Rule> = judged.iter().map(|rule| rule.rule.clone()).collect();
    let on_head = judge_all(head, &asked);
    let on_bases: Vec<Vec<Result<Judgment<Base>, Unbound>>> = bases
        .iter()
        .map(|(base, _)| judge_all(base, &asked))
        .collect();
    let compared: Vec<Vec<Result<rules::Compared<'_>, Unbound>>> = bases
        .iter()
        .zip(&on_bases)
        .map(|((base, moves), on_base)| {
            let pairs = moves.iter().map(|(from, to)| (from.as_str(), to.as_str()));
            let aligned = Alignment::of(*base, *head).moved(pairs);
            compare(&aligned, &asked, on_base, &on_head)
        })
        .collect();
    let mut said = Ruled::default();
    for (place, rule) in judged.into_iter().enumerate() {
        let against: Result<Vec<rules::Compared<'_>>, Unbound> = compared
            .iter()
            .map(|of_base| of_base.get(place).cloned().unwrap_or(Err(Unbound)))
            .collect();
        let (Some(Ok(judgment)), Ok(against)) = (on_head.get(place), against) else {
            said.rules.push(refused(&rule.rule, UNBOUND.to_owned()));
            continue;
        };
        said.add(head, (rule, judgment), &against, outside);
    }
    for rule in misplaced {
        let why = rule
            .rule
            .misplaced()
            .map_or_default(|place| place.to_string());
        said.rules.push(refused(&rule.rule, why));
    }
    let order = |left: &Finding, right: &Finding| {
        (&left.code, &left.fingerprint).cmp(&(&right.code, &right.fingerprint))
    };
    said.new.sort_by(order);
    said.owed.sort_by(order);
    said.paid.sort_by(|left, right| {
        (&left.code, &left.fingerprint).cmp(&(&right.code, &right.fingerprint))
    });
    let ids: Vec<&str> = rules.iter().map(|rule| rule.rule.id.as_str()).collect();
    said.rules
        .sort_by_key(|judgement| ids.iter().position(|id| *id == judgement.id));
    said
}

impl Ruled {
    /// Adds what `rule` says, judged as `judgment` on `head` and compared
    /// with each base as `against` says.
    fn add(
        &mut self,
        head: &Graph<'_, Head>,
        (rule, judgment): (&DefaultRule, &Judgment<Head>),
        against: &[rules::Compared<'_>],
        (installers, ignored): (&[String], &[IgnoredAt]),
    ) {
        let mut judged = Judgement {
            id: rule.rule.id.clone(),
            verdict: Some(verdict(judgment.verdict)),
            new: Split::default(),
            owed: Split::default(),
            paid: Split::default(),
            undecided: undecided(head, &rule.rule).map(|counted| Undecided {
                total: counted.total,
                installed: counted.installed,
                caught: counted.caught,
                in_a_module: counted.in_a_module,
                no_module_name: counted.no_module_name,
                installers: installers.to_vec(),
            }),
            refused: None,
        };
        let joined = joined(against);
        let found = found(head, (rule, judgment), &joined, &mut judged);
        for finding in found
            .into_iter()
            .map(|finding| at_an_ignored_path(finding, ignored))
        {
            if finding.new {
                self.new.push(finding);
            } else {
                self.owed.push(finding);
            }
        }
        let paid: BTreeSet<_> = paid(against).into_iter().collect();
        for (identity, certainty) in paid {
            judged.paid = judged.paid.and(sure(certainty));
            self.paid.push(Paid {
                code: identity.rule().to_owned(),
                fingerprint: identity.fingerprint().map(str::to_owned),
            });
        }
        self.rules.push(judged);
    }
}
