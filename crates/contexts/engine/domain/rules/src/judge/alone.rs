// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid with a set to avoid, and a rule judged with a cut, each judged on its own view: a forbid that avoids by one walk back from its second set and a search from each member that it hits, and any other rule as a group of one on the view without its cut (1.32 to 1.36 of `docs/spec/rules.md`).

use graph::{Cut, Followed, Node, Role, Set, Unbound, View};

use super::Reading;
use super::asked::{Asked, Held};
use super::plan::{Ask, Target};
use super::{naming, reaching};
use crate::breach::{Forbidden, Identity, Proof};
use crate::rule::{Forbids, Form, Rule};
use crate::verdict::Found;

/// Returns what `reading` finds of `rule`, at its place in `rules`, as
/// `ask` says that it asks, on its view without `cut`.
///
/// # Errors
///
/// Returns [`Unbound`] where the rule's set to avoid names the member in
/// hand (1.33).
pub(super) fn found<R: Role>(
    asked: &mut Asked<'_, R>,
    rules: &[Rule],
    reading: Reading,
    ask: Ask<R>,
    (cut, pays): (&Cut<R>, usize),
) -> Result<Found<R>, Unbound> {
    let Some(rule) = rules.get(ask.rule) else {
        return Ok(Found::new());
    };
    let labels: Vec<&str> = rule.followed.labels().collect();
    let followed = Followed::naming(rule.followed.point(), &labels);
    let view = asked
        .view(ask.universe, reading.positive(), &followed)
        .without(cut);
    match &rule.form {
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        } => Ok(naming::found(asked, rule, reading, &ask, cut)),
        Form::Forbid {
            avoiding: Some(avoiding),
            ..
        } => {
            let at = asked.set(avoiding, ask.universe, reading.flipped(), &rule.followed)?;
            let avoided = asked
                .get(at)
                .cloned()
                .unwrap_or_else(|| Set::of_files([], []));
            Ok(avoiding_found(asked, rule, &view, &ask, &avoided))
        }
        Form::Forbid { .. } | Form::Acyclic { .. } => {
            let one = reaching::found(asked, rules, &view, vec![ask], pays);
            Ok(one
                .into_iter()
                .next()
                .map_or_else(Found::new, |(_, found)| found))
        }
    }
}

/// Returns the breaches of `rule`, a forbid on reaching with a set to
/// avoid, on `view`: each member of `ask` that reaches a node of its second
/// set by a route that takes no step in `avoided`, proved by the chain
/// there avoiding it (1.32). Of a second set that serves every member, one
/// walk back from it, avoiding the set, gives the files that lead there:
/// only the members that hold one are searched, each among those files
/// alone, since every file of a chain there is one.
fn avoiding_found<R: Role>(
    asked: &Asked<'_, R>,
    rule: &Rule,
    view: &View<'_, R>,
    ask: &Ask<R>,
    avoided: &Set<R>,
) -> Found<R> {
    let graph = view.graph();
    let (statics, each) = match &ask.target {
        Target::Static(set) => (asked.get(*set), None),
        Target::PerMember(sets) => (None, Some(sets.as_slice())),
        Target::Members => (None, None),
    };
    let hit = statics.map(|to| view.dependents(to, avoided));
    let leading = hit.as_ref().map(|hit| view.clone().within(hit));
    let searched = leading.as_ref().unwrap_or(view);
    let mut found = Found::new();
    for (at, held) in ask.members.iter().enumerate() {
        let to = statics.or_else(|| each.and_then(|sets| sets.get(at)));
        let Some(to) = to else {
            continue;
        };
        if hit
            .as_ref()
            .is_some_and(|hit| !held.files.iter().any(|file| hit.holds_file(&graph, *file)))
        {
            continue;
        }
        let from = Set::of_files(held.files.iter().copied(), []);
        for chain in searched.chains(&from, to, avoided) {
            if let Some(reached) = reached(view, to, chain.end()) {
                found.insert(identity(rule, held, reached), Proof::Chain(chain));
            }
        }
    }
    found
}

/// Returns the breach's identity of `held`, a member of `rule`, at
/// `reached`.
fn identity<R: Role>(rule: &Rule, held: &Held<R>, reached: Forbidden) -> Identity {
    Identity::Forbid {
        rule: rule.id.clone(),
        member: held.member.clone(),
        reached,
    }
}

/// Returns what of the second set `to` the node `end` is, where it is one
/// of its files or its external packages.
fn reached<R: Role>(view: &View<'_, R>, to: &Set<R>, end: Node<R>) -> Option<Forbidden> {
    let graph = view.graph();
    match end {
        Node::File(file) if to.holds_file(&graph, file) => {
            Some(Forbidden::File(graph.path(file)?.to_owned()))
        }
        Node::External(package) if to.externals().any(|held| held == package) => {
            Some(Forbidden::Package(graph.external_name(package)?.to_owned()))
        }
        Node::File(_) | Node::External(_) => None,
    }
}
