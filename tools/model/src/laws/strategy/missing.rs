// SPDX-License-Identifier: MIT OR Apache-2.0
//! The missing imports that a drawn graph's files write, drawn from a stream of their own so that every other draw stays as it was (1.16 of `docs/spec/selector.md`).

use std::hash::{DefaultHasher, Hash, Hasher};

use super::{Graph, Missing, Random, facts};

/// The names that [`missing`] draws a missing import of: two under the
/// codebase's package `pkg`, one under the other, and one with a dot in
/// front.
const MISSING: [&str; 3] = ["pkg.gone", "pkg.gone.sub", ".rel"];

/// Returns a stream of draws of its own, seeded by what `drawn` is: so that
/// what is drawn from it leaves the stream of every other draw as it was,
/// and each law's cases stay those they were before missing names.
pub(super) fn stream_of(drawn: &impl std::fmt::Debug) -> Random {
    let mut hasher = DefaultHasher::new();
    format!("{drawn:?}").hash(&mut hasher);
    Random::new(hasher.finish())
}

/// Returns `graph` with, from each of its files once in four, a missing
/// import of a name of [`MISSING`], each as likely, with a hop word drawn
/// as [`edge`] draws one, caught once in four, looked up in a module once
/// in four, installed once in four and at an ignored path once in four;
/// and each file given a module name
/// but once in five; all
/// drawn from a stream of its own (see [`stream_of`]).
#[must_use]
pub(super) fn missing(graph: Graph) -> Graph {
    let random = &mut stream_of(&graph);
    let mut imports = Vec::new();
    for file in graph.files() {
        if random.one_in(4) {
            imports.push(Missing {
                file: file.clone(),
                name: (*random.pick(&MISSING).unwrap_or(&".rel")).to_owned(),
                loads: facts(random).0,
                caught: random.one_in(4),
                in_a_module: random.one_in(4),
                installed: random.one_in(4),
                ignored: random.one_in(4),
            });
        }
    }
    let named = graph
        .files()
        .iter()
        .filter(|_| !random.one_in(5))
        .cloned()
        .collect();
    graph.writing(imports, named)
}
