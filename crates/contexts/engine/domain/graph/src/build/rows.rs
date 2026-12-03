// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts a builder's edges in their edge rows: each file's edges of one manner and one line are one edge row into a target set, each target set is kept once, and an edge given twice is one edge.
//!
//! An edge row is a function of the edges alone: of an edge given by several
//! groups, the certain giving and then the least line is kept (2.3, 2.32 of
//! `docs/spec/graph.md`), and the edges that one file keeps of one manner and
//! one line are one edge row. So a graph given its edges one by one and in
//! groups, in any order, has the same edge rows and the same target sets.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use super::builder::Builder;
use super::freeze::rank;
use crate::edge::Manner;
use crate::line;
use crate::snapshot::EdgeRow;

/// The edge rows of a graph's edges, each with the number of its target set,
/// and the target sets in their order.
pub(super) type Rows = (Vec<EdgeRow>, Vec<Vec<u32>>);

/// One group of edges as the freeze reads it: its file's place, its
/// mechanism and hop word as a manner of certain edges, its certainty,
/// its line's rank and its line, and its target set by the builder's number.
type Group = (u32, u32, u32, u32, u32, u32);

impl Builder {
    /// Returns the edge rows of the edges, by their file, then their manner,
    /// then their line, each with the number of its target set; and the target
    /// sets, each its files rising, in the order of their files, none twice and
    /// each the target set of an edge row. `files` ranks the paths as files and
    /// `labels` the labels. None where a number of 4 bytes counts too few, or a
    /// path or a label has no rank.
    pub(super) fn rows(&self, files: &[Option<u32>], labels: &[Option<u32>]) -> Option<Rows> {
        let mut groups: Vec<Group> = Vec::with_capacity(self.edges.len());
        for edge in &self.edges {
            let manner = Manner {
                certainty: crate::edge::Certainty::Certain,
                loads: edge.loads,
                mechanism: u16::try_from(rank(labels, edge.label)?).ok()?,
            };
            let certainty = Manner {
                certainty: edge.certainty,
                ..manner
            };
            let line = line::word(edge.line);
            groups.push((
                rank(files, edge.from)?,
                manner.word(),
                certainty.word(),
                line::rank(line),
                line,
                edge.to,
            ));
        }
        groups.sort_unstable();
        let mut sets = Sets::default();
        let mut by_given: Vec<Option<u32>> = vec![None; self.sets.len()];
        let mut rows = Vec::new();
        for run in groups.chunk_by(|one, next| (one.0, one.1) == (next.0, next.1)) {
            let Some(from) = run.first().map(|group| group.0) else {
                continue;
            };
            if let [(_, _, manner, _, line, set)] = run {
                // A target set that the builder kept is one target set here
                // too: it is ranked once, however many edge rows go to it.
                let slot = by_given.get_mut(usize::try_from(*set).ok()?)?;
                let set = match slot {
                    Some(number) => *number,
                    None => *slot.insert(sets.number(ranked(self.sets.paths(*set), files)?)?),
                };
                rows.push(EdgeRow {
                    from,
                    set,
                    manner: *manner,
                    line: *line,
                });
                continue;
            }
            let mut kept: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
            {
                let mut edges: Vec<(u32, u32, u32, u32)> = Vec::new();
                for (_, _, manner, rank, line, set) in run {
                    let into = ranked(self.sets.paths(*set), files)?;
                    edges.extend(into.into_iter().map(|to| (to, *manner, *rank, *line)));
                }
                // Of one edge, the certain giving stands first, and of one
                // certainty the least line.
                edges.sort_unstable();
                edges.dedup_by_key(|edge| edge.0);
                for (to, manner, _, line) in edges {
                    kept.entry((manner, line)).or_default().push(to);
                }
            }
            for ((manner, line), files) in kept {
                let set = sets.number(files)?;
                rows.push(EdgeRow {
                    from,
                    set,
                    manner,
                    line,
                });
            }
        }
        // The edge rows stand in their order already: the groups are by their
        // file and then their mechanism and hop word, and each run's edge rows
        // by their manner and then their line.
        let (sets, renumbered) = sets.ordered();
        for row in &mut rows {
            row.set = *renumbered.get(usize::try_from(row.set).ok()?)?;
        }
        Some((rows, sets))
    }
}

/// Returns the files at `paths`, by their ranks, rising.
fn ranked(paths: &[u32], files: &[Option<u32>]) -> Option<Vec<u32>> {
    let mut ranked: Vec<u32> = paths
        .iter()
        .map(|path| rank(files, *path))
        .collect::<Option<_>>()?;
    ranked.sort_unstable();
    Some(ranked)
}

/// The target sets that edge rows go to, each kept once, numbered as each
/// first arrived until they are put in their order. The table is only
/// ever looked up, never walked, so no answer depends on its order.
#[derive(Default)]
struct Sets {
    /// The number of each target set.
    numbers: HashMap<Rc<[u32]>, u32>,
    /// The target sets, each at its number, shared with the table.
    sets: Vec<Rc<[u32]>>,
}

impl Sets {
    /// Returns the number of `files`, rising; none past what a number of
    /// 4 bytes counts.
    fn number(&mut self, files: Vec<u32>) -> Option<u32> {
        if let Some(number) = self.numbers.get(files.as_slice()) {
            return Some(*number);
        }
        let number = u32::try_from(self.sets.len()).ok()?;
        let set: Rc<[u32]> = files.into();
        self.numbers.insert(Rc::clone(&set), number);
        self.sets.push(set);
        Some(number)
    }

    /// Returns the target sets in the order of their files, and for each number
    /// that a target set arrived with, its place in that order.
    fn ordered(self) -> (Vec<Vec<u32>>, Vec<u32>) {
        drop(self.numbers);
        let mut sets: Vec<(Rc<[u32]>, u32)> = self.sets.into_iter().zip(0..).collect();
        sets.sort_unstable();
        let mut renumbered = vec![0; sets.len()];
        for ((_, number), place) in sets.iter().zip(0..) {
            if let Some(slot) = usize::try_from(*number)
                .ok()
                .and_then(|at| renumbered.get_mut(at))
            {
                *slot = place;
            }
        }
        (
            sets.into_iter().map(|(files, _)| files.to_vec()).collect(),
            renumbered,
        )
    }
}
