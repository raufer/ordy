// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that a selector names on a reading of a graph, with the member in hand, and what a graph's files name on it (sections 1 to 4 of `docs/spec/selector.md`).

use crate::graph::{
    Certainty, Edges, Files, Followed, Graph, dependents, importers, imports, reach,
};

use super::set::Selector;

/// A reading of a graph: the graph read at every positive position, and
/// the one read at every negative position (5.1 of `docs/spec/rules.md`),
/// with the edges that a reach or a dependents follows for what it is not
/// given itself: the rule's, or every edge outside a rule (3.7). The right
/// part of a difference is read with the two swapped (4.4).
#[derive(Clone, Copy, Debug)]
pub struct Reading<'c> {
    /// The graph that reach and dependents follow at a positive position.
    pub positive: Certainty,
    /// The graph that reach and dependents follow at a negative position.
    pub negative: Certainty,
    /// The edges that a reach or a dependents follows for what it is not
    /// given itself.
    pub followed: &'c Followed,
}

impl Reading<'_> {
    /// Returns the reading with its two graphs swapped: the reading of a
    /// place of the other sign.
    #[must_use]
    pub const fn flipped(self) -> Self {
        Self {
            positive: self.negative,
            negative: self.positive,
            followed: self.followed,
        }
    }

    /// Returns the reading with `followed` as the edges that a reach or a
    /// dependents follows for what it is not given itself.
    #[must_use]
    pub const fn following(self, followed: &Followed) -> Reading<'_> {
        Reading {
            positive: self.positive,
            negative: self.negative,
            followed,
        }
    }
}

/// The member in hand: the files that `self` names, and those that
/// `siblings(self)` names, as the subject is read at each sign. The positive
/// side is the subject read on the same reading as the place where the name
/// stands, so that a name in the second part of a difference, read with the
/// binding flipped, takes the subject as the other reading gives it.
#[derive(Clone, Copy, Debug)]
pub struct Binding<'m> {
    /// The files of the member in hand, as the reading gives the subject.
    pub member: &'m Files,
    /// The files of every other member, as the reading gives the subject.
    pub siblings: &'m Files,
    /// The files of the member in hand, as the flipped reading gives the
    /// subject: none where that reading holds no such member.
    pub member_flipped: &'m Files,
    /// The files of every other member, as the flipped reading gives the
    /// subject.
    pub siblings_flipped: &'m Files,
}

impl Binding<'_> {
    /// Returns the binding with its two readings of the subject swapped.
    #[must_use]
    pub const fn flipped(self) -> Self {
        Self {
            member: self.member_flipped,
            siblings: self.siblings_flipped,
            member_flipped: self.member,
            siblings_flipped: self.siblings,
        }
    }
}

/// Says that `self` or `siblings(self)` stands where no member is in hand,
/// so the rule that holds it is an error, judged on no graph (4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unbound;

/// Returns the set that `selector` names on `graph`, read as `reading`
/// gives, with `binding` as the member in hand.
///
/// # Errors
///
/// Returns [`Unbound`] where the selector holds `self` or `siblings(self)`
/// and `binding` is `None`.
pub fn evaluate(
    selector: &Selector,
    graph: &Graph,
    reading: Reading<'_>,
    binding: Option<Binding<'_>>,
) -> Result<Files, Unbound> {
    let set = |part: &Selector, reading: Reading<'_>| evaluate(part, graph, reading, binding);
    Ok(match selector {
        Selector::Paths(paths) => {
            let files = graph.file_set();
            paths
                .iter()
                .filter(|path| files.contains(*path))
                .cloned()
                .collect()
        }
        Selector::Unit(name) => graph.unit_files(name),
        Selector::Kind(kind) => graph.files_of(*kind),
        Selector::Union(first, second) => set(first, reading)?
            .union(&set(second, reading)?)
            .cloned()
            .collect(),
        Selector::Intersection(first, second) => set(first, reading)?
            .intersection(&set(second, reading)?)
            .cloned()
            .collect(),
        Selector::Difference(first, second) => {
            let second = evaluate(
                second,
                graph,
                reading.flipped(),
                binding.map(Binding::flipped),
            )?;
            set(first, reading)?.difference(&second).cloned().collect()
        }
        Selector::Reach(part, own) => reach(
            &set(part, reading)?,
            &graph.followed(reading.positive, &own.over(reading.followed)),
        ),
        Selector::Dependents(part, own) => dependents(
            &set(part, reading)?,
            &graph.followed(reading.positive, &own.over(reading.followed)),
        ),
        Selector::Imports(part) => imports(&set(part, reading)?, &names(graph, reading)),
        Selector::Importers(part) => importers(&set(part, reading)?, &names(graph, reading)),
        Selector::Member => binding.ok_or(Unbound)?.member.clone(),
        Selector::Siblings => binding.ok_or(Unbound)?.siblings.clone(),
    })
}

/// Returns what the files of `graph` name on the graph that `reading` reads
/// at a positive place: every edge by an import statement, at no point and
/// of no mechanism that the reading follows (2.12 to 2.15 of
/// `docs/spec/graph.md`).
pub(crate) fn names(graph: &Graph, reading: Reading<'_>) -> Edges {
    #[cfg(test)]
    {
        use crate::graph::IMPORT_STATEMENT;
        use crate::rules::fault::{Fault, carries};
        if carries(Fault::NamesFollowThePoint) {
            let followed = Followed::naming(reading.followed.up_to, &[IMPORT_STATEMENT]);
            return graph
                .named(reading.positive)
                .intersection(&graph.followed(reading.positive, &followed))
                .cloned()
                .collect();
        }
    }
    graph.named(reading.positive)
}
