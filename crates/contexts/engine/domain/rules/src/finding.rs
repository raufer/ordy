// SPDX-License-Identifier: MIT OR Apache-2.0
//! A finding: one breach as one diagnostic, with what a record of it needs that the domain knows: its code, its mode, its verdict, its fingerprint, where the author acts, and its chain (section 4 of `docs/spec/record.md`).

use std::num::NonZeroU32;

use graph::{Certainty, FileId, Graph, Hop, Node, Role, Witness};

use crate::breach::{Breach, Proof};
use crate::verdict::{Judgment, Verdict};

/// What a rule does with its breaches (3.1 of `docs/spec/record.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mode {
    /// It records them, and refuses nothing.
    Report,
    /// It records them, and refuses the change where 5.1 of
    /// `docs/spec/check.md` says: a new possible breach refuses nothing.
    Hold,
}

/// Where the author acts on a breach: a file, and the line that states the
/// first edge of its chain, where the chain has one that keeps a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span<R: Role> {
    /// The file.
    pub file: FileId<R>,
    /// The line, from 1.
    pub line: Option<NonZeroU32>,
}

/// One breach as one diagnostic: what a record's finding needs that the
/// domain knows. Its message, and a rule's `why` and `fix`, are spelled
/// where it is written; its state needs a base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding<'j, R: Role> {
    /// The id of the rule that the breach breaks.
    pub code: &'j str,
    /// The rule's mode: `Hold` for every rule until a declaration can state
    /// another.
    pub mode: Mode,
    /// `Broken` for a certain breach, `PossiblyBroken` for a possible one.
    pub verdict: Verdict,
    /// With `code`, the breach's identity: a forbid's member and the file
    /// or the external package that it reaches, by its name, or an acyclic
    /// rule's two members, the first first.
    pub fingerprint: [&'j str; 2],
    /// Where the author acts: the first edge of the chain, the file that it
    /// goes from and its line; a breach of no hop at its member's file.
    pub span: Span<R>,
    /// The chain's hops in the route's order: a forbid's chain, a forbid's
    /// one edge with `direct = true`, or an acyclic rule's chain there and
    /// then back.
    pub chain: Vec<Hop<R>>,
}

/// Returns the findings of `judgment` on `graph`, one for each breach, in
/// the order of their identities: each breach of a rule's judgment, whose
/// proof starts at a member's file.
#[must_use]
pub fn findings<'j, R: Role>(
    graph: &Graph<'_, R>,
    judgment: &'j Judgment<R>,
) -> Vec<Finding<'j, R>> {
    judgment
        .breaches
        .iter()
        .filter_map(|breach| finding(graph, breach))
        .collect()
}

/// Returns the finding of `breach` on `graph`; none where its proof starts
/// at no file: a rule's starts at a member's.
#[must_use]
pub fn finding<'j, R: Role>(graph: &Graph<'_, R>, breach: &'j Breach<R>) -> Option<Finding<'j, R>> {
    let (start, chain) = match &breach.proof {
        Proof::Chain(witness) => (start(witness), witness.hops.clone()),
        Proof::Hop(hop) => (Some(hop.from()), vec![*hop]),
        Proof::Cycle { there, back } => (
            start(there),
            there.hops.iter().chain(&back.hops).copied().collect(),
        ),
    };
    let span = chain.first().map_or(
        Span {
            file: start?,
            line: None,
        },
        |hop| Span {
            file: hop.from(),
            line: match hop {
                Hop::File(edge) => graph.line(*edge),
                Hop::External(edge) => graph.external_line(*edge),
                Hop::Missing(missing) => graph.written_line(*missing),
            },
        },
    );
    let verdict = match breach.certainty {
        Certainty::Certain => Verdict::Broken,
        Certainty::Possible => Verdict::PossiblyBroken,
    };
    Some(Finding {
        code: breach.identity.rule(),
        mode: Mode::Hold,
        verdict,
        fingerprint: breach.identity.fingerprint(),
        span,
        chain,
    })
}

/// Returns the file that `witness` starts at, where it starts at one: a
/// rule's chain starts at a member's file.
const fn start<R: Role>(witness: &Witness<R>) -> Option<FileId<R>> {
    match witness.start {
        Node::File(file) => Some(file),
        Node::External(_) => None,
    }
}
