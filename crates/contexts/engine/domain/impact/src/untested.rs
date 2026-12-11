// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change touches and that no test reaches.

use std::collections::BTreeSet;

use graph::{Direction, Graph, Head, Role, Set};

use crate::change::{Change, tests};
use crate::walk::followed;

/// Returns the path of each file that one of `changes` touches, is no test
/// module, and that no test module of `head` reaches, on the head's graph or
/// on the graph of a base, in the order of the paths.
pub(crate) fn untested(head: &Graph<'_, Head>, changes: &[Change<'_, '_, '_>]) -> Vec<String> {
    let mut left: BTreeSet<&str> = changes
        .iter()
        .flat_map(|change| change.touched.iter().copied())
        .filter(|path| !graph::test_module(path))
        .collect();
    let suite: Vec<&str> = tests(head).map(|(_, path)| path).collect();
    take_reached(&mut left, head, &suite);
    for change in changes {
        take_reached(&mut left, &change.aligned.base(), &suite);
    }
    left.into_iter().map(str::to_owned).collect()
}

/// Takes out of `left` each file that a file of `suite` reaches on `graph`.
fn take_reached<R: Role>(left: &mut BTreeSet<&str>, graph: &Graph<'_, R>, suite: &[&str]) {
    if left.is_empty() {
        return;
    }
    let from = Set::of_files(suite.iter().filter_map(|path| graph.file(path)), []);
    let none = Set::of_files([], []);
    let reached = graph.reached(&from, &followed(), &none, Direction::Reach);
    for (file, _) in reached.files {
        if let Some(path) = graph.path(file) {
            left.remove(path);
        }
    }
}
