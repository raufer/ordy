// SPDX-License-Identifier: MIT OR Apache-2.0
//! The walk: for each file of the base that reaches one of some files, the one that its chain ends at, how many hops away, and how surely, from one walk back of the certain graph and, where that reaches too little, one of the possible graph.

use std::collections::BTreeSet;

use graph::{Base, Certainty, FileId, Followed, Graph, Point};

/// What a file's chain to the nearest of some files is, its hops not told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Near {
    /// The file that the chain ends at.
    pub(crate) end: FileId<Base>,
    /// How many hops the chain has.
    pub(crate) hops: usize,
    /// How sure the chain is.
    pub(crate) certainty: Certainty,
}

/// Returns what the selection follows: the edges of every mechanism and of
/// every hop word, so that it misses none that the code could load by.
pub(crate) const fn followed() -> Followed {
    Followed::up_to(Point::Mentioned)
}

/// Returns, for each file of `base` by its index, the chain from it to the
/// nearest file of `to`, none where it reaches none: the witness from the
/// file to `to` (3.14 of `docs/spec/graph.md`), on the certain graph where
/// there is one and else on the possible one. The possible graph is walked
/// only where a file of `asked` is left without one.
///
/// A walk goes back from `to` a layer at a time, each layer in the order of
/// its paths: the first file of a layer that a file has an edge into is the
/// least, and so the next of its chain, the shortest and the first of the
/// shortest (3.5, 3.6, 3.18).
pub(crate) fn nearest(
    base: &Graph<'_, Base>,
    to: &BTreeSet<FileId<Base>>,
    asked: &[FileId<Base>],
) -> Vec<Option<Near>> {
    let mut near: Vec<Option<Near>> = vec![None; base.files().len()];
    for certainty in [Certainty::Certain, Certainty::Possible] {
        let found = on(base, certainty, to);
        for (held, reached) in near.iter_mut().zip(found) {
            *held = held.or(reached);
        }
        if asked.iter().all(|file| of(&near, *file).is_some()) {
            break;
        }
    }
    near
}

/// Returns what `near` holds of `file`.
pub(crate) fn of(near: &[Option<Near>], file: FileId<Base>) -> Option<Near> {
    near.get(place(file)).copied().flatten()
}

/// Returns, for each file of `base` by its index, its chain to the nearest
/// file of `to` on the graph read at `certainty`.
fn on(
    base: &Graph<'_, Base>,
    certainty: Certainty,
    to: &BTreeSet<FileId<Base>>,
) -> Vec<Option<Near>> {
    let followed = followed();
    let view = base.view(certainty, &followed);
    let mut near: Vec<Option<Near>> = vec![None; base.files().len()];
    let mut layer: Vec<(FileId<Base>, FileId<Base>)> = to.iter().map(|end| (*end, *end)).collect();
    let mut hops = 0;
    for (file, end) in &layer {
        hold(&mut near, *file, (*end, hops, certainty));
    }
    while !layer.is_empty() {
        hops += 1;
        let mut next = Vec::new();
        for (after, end) in &layer {
            for edge in view.edges_to(*after) {
                if hold(&mut near, edge.from, (*end, hops, certainty)) {
                    next.push((edge.from, *end));
                }
            }
        }
        next.sort_unstable();
        layer = next;
    }
    near
}

/// Holds in `near` that the chain of `file` ends at the first of `chain`,
/// has so many hops and is so sure; returns whether none was held.
fn hold(
    near: &mut [Option<Near>],
    file: FileId<Base>,
    chain: (FileId<Base>, usize, Certainty),
) -> bool {
    let (end, hops, certainty) = chain;
    match near.get_mut(place(file)) {
        Some(held @ None) => {
            *held = Some(Near {
                end,
                hops,
                certainty,
            });
            true
        }
        Some(Some(_)) | None => false,
    }
}

/// Returns the place of `file` in a list of its graph's files.
fn place(file: FileId<Base>) -> usize {
    usize::try_from(file.index()).unwrap_or(usize::MAX)
}
