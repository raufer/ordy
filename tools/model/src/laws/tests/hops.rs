// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges that a rule or a question follows, the edges that files name, and routes and chains on them, read a second time by brute force from the graph page's definitions alone (2.8 to 2.15 and section 3 of `docs/spec/graph.md`).
//!
//! Nothing here calls `rules`, `selector`, the routes of `graph` or the
//! edges it follows: an edge is followed by the page's list of what each
//! point includes, and a route is found by trying the routes that pass no file
//! twice, until one arrives.

use crate::graph::{Certainty, Edges, File, Files, Followed, Graph, Loads, Point};

/// Returns whether `point` includes an edge whose target `loads` so: the
/// hop words that the page lists for it, each point listing those of the
/// one before it.
fn includes(point: Point, loads: Loads) -> bool {
    let at_import = [Loads::AtImport];
    let loaded = [Loads::AtImport, Loads::Later];
    let mentioned = [Loads::AtImport, Loads::Later, Loads::ForTypes];
    match point {
        Point::AtImport => at_import.contains(&loads),
        Point::Loaded => loaded.contains(&loads),
        Point::Mentioned => mentioned.contains(&loads),
    }
}

/// Returns the edges of `graph` between files of `universe` that `followed`
/// follows, read at `certainty`: each certain edge, or each edge, whose hop
/// word the point includes and whose mechanism is named, or of any
/// mechanism where none is named, a set of none naming none.
pub(super) fn edges(
    graph: &Graph,
    certainty: Certainty,
    followed: &Followed,
    universe: &Files,
) -> Edges {
    graph
        .edges()
        .iter()
        .filter(|edge| universe.contains(&edge.from) && universe.contains(&edge.to))
        .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
        .filter(|edge| includes(followed.up_to, edge.loads))
        .filter(|edge| match &followed.mechanisms {
            Some(named) if !named.is_empty() => named.contains(&edge.mechanism),
            Some(_) | None => true,
        })
        .map(|edge| (edge.from.clone(), edge.to.clone()))
        .collect()
}

/// Returns the edges of `graph` between files of `universe` that a file
/// names up to `point`, read at `certainty`: each certain edge, or each
/// edge, known by an import statement, the label that the strategies give
/// it, whose hop word the page lists for the point; an edge by a parent
/// package or by any other label is never named.
pub(super) fn named(graph: &Graph, certainty: Certainty, universe: &Files, point: Point) -> Edges {
    graph
        .edges()
        .iter()
        .filter(|edge| universe.contains(&edge.from) && universe.contains(&edge.to))
        .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
        .filter(|edge| includes(point, edge.loads))
        .filter(|edge| edge.mechanism == "import statement")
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
