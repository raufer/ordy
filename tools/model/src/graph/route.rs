// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reach, dependents, the chain and the components, on one set of edges, and imports and importers, one hop on the edges that files name (3.1 to 3.7 and 2.12 to 2.14 of `docs/spec/graph.md`).

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use super::edges::Edges;
use super::given::{File, Files};

/// Returns the reach of `from` on `edges`: every file that a file of `from`
/// reaches, the files of `from` among them (3.3).
#[must_use]
pub fn reach(from: &Files, edges: &Edges) -> Files {
    walk(from, edges, |(before, after)| (before, after))
}

/// Returns the dependents of `to` on `edges`: every file that reaches a file
/// of `to`, the files of `to` among them (3.4).
#[must_use]
pub fn dependents(to: &Files, edges: &Edges) -> Files {
    walk(to, edges, |(before, after)| (after, before))
}

/// Returns the components of `files` on `edges`: each a set of the files
/// each of which reaches every other, part of no larger such set, so that
/// every file is in exactly one, and a file that reaches back to none is
/// one alone; in the order of their first paths (3.10).
#[must_use]
pub fn components(files: &Files, edges: &Edges) -> Vec<Files> {
    let mut found: std::collections::BTreeSet<Files> = std::collections::BTreeSet::new();
    for file in files {
        let alone = Files::from([file.clone()]);
        let there = reach(&alone, edges);
        let back = dependents(&alone, edges);
        found.insert(there.intersection(&back).cloned().collect());
    }
    found.into_iter().collect()
}

/// Returns the imports of `from` on `named`: every file that a file of
/// `from` names, by one edge, and no other (3.10 to 3.12 of
/// `docs/spec/selector.md`).
#[must_use]
pub fn imports(from: &Files, named: &Edges) -> Files {
    named
        .iter()
        .filter(|(before, _)| from.contains(before))
        .map(|(_, after)| after.clone())
        .collect()
}

/// Returns the importers of `to` on `named`: every file that names a file
/// of `to`, by one edge, and no other.
#[must_use]
pub fn importers(to: &Files, named: &Edges) -> Files {
    named
        .iter()
        .filter(|(_, after)| to.contains(after))
        .map(|(before, _)| before.clone())
        .collect()
}

/// Returns every file that `start` reaches when each edge is read through
/// `direction` as a pair of the file it leaves and the file it enters.
fn walk<'e>(
    start: &Files,
    edges: &'e Edges,
    direction: impl Fn((&'e File, &'e File)) -> (&'e File, &'e File),
) -> Files {
    let mut reached = start.clone();
    let mut frontier: Vec<File> = start.iter().cloned().collect();
    while let Some(file) = frontier.pop() {
        for (leaves, enters) in edges
            .iter()
            .map(|(before, after)| direction((before, after)))
        {
            if *leaves == file && reached.insert(enters.clone()) {
                frontier.push(enters.clone());
            }
        }
    }
    reached
}

/// Returns the chain from `from` to `to` on `edges`: of the routes that start
/// at a file of `from` and end at a file of `to`, the shortest, and of the
/// shortest the one whose paths come first (3.5, 3.6); `None` where no file
/// of `from` reaches a file of `to`.
#[must_use]
pub fn chain(from: &Files, to: &Files, edges: &Edges) -> Option<Vec<File>> {
    let distance = distances(to, edges);
    let (mut left, first) = from
        .iter()
        .filter_map(|file| distance.get(file).map(|steps| (*steps, file)))
        .min()?;
    let mut at = first.clone();
    let mut route = vec![at.clone()];
    while left > 0 {
        let next = edges
            .iter()
            .filter(|(before, after)| *before == at && distance.get(after) == Some(&(left - 1)))
            .map(|(_, after)| after)
            .min()?
            .clone();
        route.push(next.clone());
        at = next;
        left -= 1;
    }
    Some(route)
}

/// Returns, for each file that reaches a file of `to`, the fewest edges of a
/// route from it to a file of `to`.
fn distances(to: &Files, edges: &Edges) -> BTreeMap<File, usize> {
    let mut distance: BTreeMap<File, usize> = to.iter().map(|file| (file.clone(), 0)).collect();
    let mut layer: Vec<File> = to.iter().cloned().collect();
    let mut steps = 0;
    while !layer.is_empty() {
        steps += 1;
        let mut next = Vec::new();
        for file in &layer {
            for (before, _) in edges.iter().filter(|(_, after)| after == file) {
                if let Entry::Vacant(slot) = distance.entry(before.clone()) {
                    slot.insert(steps);
                    next.push(before.clone());
                }
            }
        }
        layer = next;
    }
    distance
}
