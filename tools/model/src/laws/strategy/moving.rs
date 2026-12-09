// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head whose files a change moved, with the moves that pair them with the base's (7.11 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{File, Graph};
use crate::rules::Moves;

use super::super::random::Random;

/// Returns `graph` with each of its files moved once in four, to its path
/// under `moved/`, its edges, units, kind and edges into external packages
/// going with it, and the moves that take each from its old path to its
/// new one. Once in eight, the moves also hold one from a file that stays
/// to the new path of a file that moved: both graphs hold its first path,
/// and two moves name its second, so that neither of the two pairs. The
/// moves are given in a random order.
#[must_use]
pub fn moved(random: &mut Random, graph: &Graph) -> (Graph, Moves) {
    let mut to: BTreeMap<File, File> = BTreeMap::new();
    for file in graph.files() {
        if random.one_in(4) {
            to.insert(file.clone(), format!("moved/{file}"));
        }
    }
    let path = |file: &File| to.get(file).cloned().unwrap_or_else(|| file.clone());
    let files = graph.files().iter().map(path).collect();
    let edges = graph
        .edges()
        .iter()
        .map(|edge| {
            let mut edge = edge.clone();
            edge.from = path(&edge.from);
            edge.to = path(&edge.to);
            edge
        })
        .collect();
    let units = graph
        .units()
        .iter()
        .map(|unit| {
            let mut unit = unit.clone();
            unit.files = unit.files.iter().map(path).collect();
            unit
        })
        .collect();
    let tests = graph.tests().iter().map(path).collect();
    let externals = graph
        .externals()
        .iter()
        .map(|edge| {
            let mut edge = edge.clone();
            edge.file = path(&edge.file);
            edge
        })
        .collect();
    let mut given: Vec<(&str, &str)> = to
        .iter()
        .map(|(from, to)| (from.as_str(), to.as_str()))
        .collect();
    let stays = graph.files().iter().find(|file| !to.contains_key(*file));
    if let (Some(stays), Some((_, moved))) = (stays, to.iter().next())
        && random.one_in(8)
    {
        given.push((stays.as_str(), moved.as_str()));
    }
    random.shuffle(&mut given);
    let head = Graph::unchecked(files, edges, units)
        .tested(tests)
        .leading_out(externals);
    (head, Moves::of(&given))
}
