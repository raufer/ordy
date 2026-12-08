// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each rule asks on one reading, its members and its second set, and the rules grouped by the view that they follow, so that each group shares one closure.

use std::collections::BTreeMap;

use graph::{Cut, Followed, Role, Set, Unbound};

use super::Reading;
use super::asked::{Asked, Held};
use super::{alone, naming, reaching};
use crate::rule::{Forbids, Form, Rule};
use crate::verdict::Found;

/// What one rule asks on one reading: its universe, its members, and what
/// they must not reach or name, or that they are judged against each other.
pub(super) struct Ask<R: Role> {
    /// The rule's place in the rule set.
    pub(super) rule: usize,
    /// The number of its universe.
    pub(super) universe: usize,
    /// Its members, in the order of their names.
    pub(super) members: Vec<Held<R>>,
    /// What its members are judged against.
    pub(super) target: Target<R>,
}

/// What a rule's members are judged against.
pub(super) enum Target<R: Role> {
    /// A forbid's second set, one for every member: the number of the set
    /// asked.
    Static(usize),
    /// A forbid's second set for each member, in their order: one that
    /// names the member in hand.
    PerMember(Vec<Set<R>>),
    /// Each other: an acyclic rule's members.
    Members,
}

/// What a group of rules shares: their universe's number, and what they
/// follow, by its point and its labels.
type Shared = (usize, graph::Point, Vec<String>);

/// Returns what `reading` finds of each rule of `rules` that `which` names,
/// in their order, each found by its identity with its proof; nothing for
/// a rule that it does not name; [`Unbound`] for a rule whose subject names
/// the member in hand. A group of rules whose closure on files would take
/// more than `pays` words is asked of the unit graph first. A rule with a
/// cut in `cuts`, at its own place, and a forbid on reaching with a set to
/// avoid are each judged alone, on their own view.
pub(super) fn found<R: Role>(
    asked: &mut Asked<'_, R>,
    rules: &[Rule],
    reading: Reading,
    (which, cuts): (&[bool], &[Cut<R>]),
    pays: usize,
) -> Vec<Result<Found<R>, Unbound>> {
    let none = Cut::of([]);
    let mut found: Vec<Result<Found<R>, Unbound>> =
        rules.iter().map(|_| Ok(Found::new())).collect();
    let mut groups: BTreeMap<Shared, Vec<Ask<R>>> = BTreeMap::new();
    for (at, rule) in rules.iter().enumerate() {
        if !which.get(at).copied().unwrap_or(false) {
            continue;
        }
        let ask = match ask(asked, rule, at, reading) {
            Ok(ask) => ask,
            Err(unbound) => {
                set(&mut found, at, Err(unbound));
                continue;
            }
        };
        let cut = cuts.get(at).filter(|cut| !cut.is_empty());
        let avoids = matches!(
            rule.form,
            Form::Forbid {
                forbids: Forbids::Reaching,
                avoiding: Some(_),
                ..
            }
        );
        if cut.is_some() || avoids {
            let one = alone::found(asked, rules, reading, ask, (cut.unwrap_or(&none), pays));
            set(&mut found, at, one);
            continue;
        }
        if let Form::Forbid {
            forbids: Forbids::Naming,
            ..
        } = rule.form
        {
            let one = naming::found(asked, rule, reading, &ask, &none);
            set(&mut found, at, Ok(one));
            continue;
        }
        let labels = rule.followed.labels().map(str::to_owned).collect();
        let shared = (ask.universe, rule.followed.point(), labels);
        groups.entry(shared).or_default().push(ask);
    }
    for ((universe, point, labels), asks) in groups {
        let named: Vec<&str> = labels.iter().map(String::as_str).collect();
        let followed = Followed::naming(point, &named);
        let view = asked.view(universe, reading.positive(), &followed);
        for (at, one) in reaching::found(asked, rules, &view, asks, pays) {
            set(&mut found, at, Ok(one));
        }
    }
    found
}

/// Puts `one` at `at` of `found`.
fn set<R: Role>(
    found: &mut [Result<Found<R>, Unbound>],
    at: usize,
    one: Result<Found<R>, Unbound>,
) {
    if let Some(slot) = found.get_mut(at) {
        *slot = one;
    }
}

/// Returns what `rule`, at `at` of its rule set, asks on `reading`.
///
/// # Errors
///
/// Returns [`Unbound`] where its subject names the member in hand.
pub(super) fn ask<R: Role>(
    asked: &mut Asked<'_, R>,
    rule: &Rule,
    at: usize,
    reading: Reading,
) -> Result<Ask<R>, Unbound> {
    let universe = asked.universe(&rule.universe);
    let followed = &rule.followed;
    let subject = rule.form.subject();
    let members = asked.members(subject, universe, reading, followed)?;
    let target = match &rule.form {
        Form::Forbid { to, .. } if to.names_a_member() => {
            let flipped = asked.members(subject, universe, reading.flipped(), followed)?;
            let signs = reading.signs(followed);
            Target::PerMember(asked.in_hand(to, universe, signs, (&members, &flipped)))
        }
        Form::Forbid { to, .. } => Target::Static(asked.set(to, universe, reading, followed)?),
        Form::Acyclic { .. } => Target::Members,
    };
    Ok(Ask {
        rule: at,
        universe,
        members,
        target,
    })
}
