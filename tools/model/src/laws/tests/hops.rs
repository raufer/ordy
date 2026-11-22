// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges that a rule or a question counts, and routes and chains on them, read a second time by brute force from the graph page's definitions alone (2.8 to 2.11 and section 3 of `docs/spec/graph.md`).
//!
//! Nothing here calls `rules`, `selector`, the routes of `graph` or what
//! it counts: an edge is counted by the page's list of what each point
//! includes, and a route is found by trying the routes that pass no file
//! twice, until one arrives.

use crate::graph::{Certainty, Counted, Edges, File, Files, Graph, Point, When};

/// Returns whether `point` includes an edge of `when`: the whens that the
/// page lists for it, each point listing those of the one before it.
fn includes(point: Point, when: When) -> bool {
    let at_import = [When::AtImport];
    let loaded = [When::AtImport, When::Later];
    let mentioned = [When::AtImport, When::Later, When::ForTypes];
    match point {
        Point::AtImport => at_import.contains(&when),
        Point::Loaded => loaded.contains(&when),
        Point::Mentioned => mentioned.contains(&when),
    }
}

/// Returns the edges of `graph` that `counted` counts, read at `certainty`:
/// each certain edge, or each edge, whose when the point includes and whose
/// mechanism is named, or of any mechanism where none is named.
pub(super) fn edges(graph: &Graph, certainty: Certainty, counted: &Counted) -> Edges {
    graph
        .edges()
        .iter()
        .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
        .filter(|edge| includes(counted.up_to, edge.when))
        .filter(|edge| {
            counted
                .mechanisms
                .as_ref()
                .is_none_or(|named| named.contains(&edge.mechanism))
        })
        .map(|edge| (edge.from.clone(), edge.to.clone()))
        .collect()
}

/// Returns whether some route from `from` to `to` on `edges` passes no file
/// twice, `from` alone where the two are one.
pub(super) fn routed(edges: &Edges, from: &File, to: &File) -> bool {
    arrives(edges, to, &mut vec![from.clone()])
}

/// Extends `route` by each edge out of its last file to a file it does not
/// hold, until one of the routes so made ends at `to`.
fn arrives(edges: &Edges, to: &File, route: &mut Vec<File>) -> bool {
    let last = route.last().cloned().unwrap();
    if last == *to {
        return true;
    }
    for (_, next) in edges.iter().filter(|(before, _)| *before == last) {
        if !route.contains(next) {
            route.push(next.clone());
            let arrived = arrives(edges, to, route);
            route.pop();
            if arrived {
                return true;
            }
        }
    }
    false
}

/// Returns the chain from `from` to `to`: of every route from a file of the
/// first to a file of the second that passes no file twice, the shortest,
/// then the first by its paths.
pub(super) fn chain(edges: &Edges, from: &Files, to: &Files) -> Option<Vec<File>> {
    let mut best = None;
    for start in from {
        shortest(edges, to, &mut vec![start.clone()], &mut best);
    }
    best
}

/// Extends `route` by every edge out of its last file to a file it does not
/// hold, keeping in `best` the shortest and first route that ends at a file
/// of `to`. A route stops at the first such file and grows no longer than
/// `best`, since a longer route is never the shortest.
fn shortest(edges: &Edges, to: &Files, route: &mut Vec<File>, best: &mut Option<Vec<File>>) {
    if best.as_ref().is_some_and(|best| route.len() > best.len()) {
        return;
    }
    let last = route.last().cloned().unwrap();
    if to.contains(&last) {
        if best
            .as_ref()
            .is_none_or(|best| (route.len(), &*route) < (best.len(), best))
        {
            *best = Some(route.clone());
        }
        return;
    }
    for (_, next) in edges.iter().filter(|(before, _)| *before == last) {
        if !route.contains(next) {
            route.push(next.clone());
            shortest(edges, to, route, best);
            route.pop();
        }
    }
}
