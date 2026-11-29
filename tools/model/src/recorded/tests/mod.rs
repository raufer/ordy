// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded files of `tests/python/`: `census.rs` holds them to the grid and to the trees made by hand, and a text that is cut, opened otherwise or written otherwise to be no recorded file; `given.rs` holds the model's reading under given roots to each recorded answer, and the judge to find what is planted.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::Certainty;
use crate::written::{module_name, read as read_codebase};

use super::{Gives, Recording, Tree, read};

mod census;
mod given;

/// The recorded files, each with its family's name, in the order of
/// [`super::families`].
const FILES: [(&str, &str); 7] = [
    ("first", include_str!("../../../tests/python/first.txt")),
    ("under-0", include_str!("../../../tests/python/under-0.txt")),
    ("under-1", include_str!("../../../tests/python/under-1.txt")),
    (
        "under-2-held",
        include_str!("../../../tests/python/under-2-held.txt"),
    ),
    (
        "under-2-bare",
        include_str!("../../../tests/python/under-2-bare.txt"),
    ),
    ("under-3", include_str!("../../../tests/python/under-3.txt")),
    ("hand", include_str!("../../../tests/python/hand.txt")),
];

/// Returns the recorded file of the family `family`, read.
fn recording(family: &str) -> Recording {
    let (_, text) = FILES.iter().find(|(name, _)| *name == family).unwrap();
    read(text).unwrap()
}

/// Returns what the model reads each file asked of `tree` as giving,
/// under the roots given in `order`: its module name, the targets of its
/// certain edges and of the edges that are possible alone, the external
/// packages that it names and the missing imports that it writes.
fn modelled(tree: &Tree, order: &[String]) -> BTreeMap<String, Gives> {
    let codebase = tree.given(order);
    let as_read = read_codebase(&codebase);
    let gives = |file: &String| {
        let to = |certainty| -> BTreeSet<String> {
            let edges = as_read.edges.iter().filter(|edge| edge.from == *file);
            let sure = edges.filter(|edge| edge.certainty == certainty);
            sure.map(|edge| edge.to.clone()).collect()
        };
        let certain = to(Certainty::Certain);
        let external = as_read.external.iter().filter(|edge| edge.file == *file);
        let missing = as_read.missing.iter().filter(|import| import.file == *file);
        Gives {
            module: module_name(file, &codebase),
            possible: to(Certainty::Possible)
                .difference(&certain)
                .cloned()
                .collect(),
            certain,
            external: external.map(|edge| edge.package.clone()).collect(),
            missing: missing.map(|import| import.name.clone()).collect(),
        }
    };
    tree.asked
        .iter()
        .map(|file| (file.clone(), gives(file)))
        .collect()
}
