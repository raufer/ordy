// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's lines that a profile of this version's own command rarely or never carries: cycles that only possible edges close, a root given, and a project passed over for a stated root that holds no file.

use formats::{Bounded, Listed, Outcome, Output, PassedOver, Possible, RootSource, UsedRoot, Why};
use serde_json::Map;

use super::made::{profile, unread};
use crate::render;

/// Returns the paths `names`, owned.
fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns the rendering of the result of `ordy profile` that carries `held`, with no next action.
fn rendered(held: &formats::Profile) -> String {
    render(&Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: held.value(),
        },
        Vec::new(),
    ))
}

/// The cycles that only possible edges close are rendered with the files of their largest: one of them is said in the singular, with its size, and two or more with the size of the largest.
///
/// Scenario: two results of `ordy profile` are rendered with no next action, each of 20 source files and no cycle at import, read under the top, inferred: one with one cycle that only possible edges close, of `a.py` and `b.py`; and one with four such cycles, the largest of `c.py`, `d.py` and `e.py`, so that the count and the size differ.
///
/// Expected behavior:
/// - the first says `1 cycle that only possible edges close, of 2 files:` and lists `a.py` and `b.py` under it;
/// - the second says `4 cycles that only possible edges close, the largest of 3 files:` and lists `c.py`, `d.py` and `e.py` under it.
#[test]
fn the_cycles_that_only_possible_edges_close_are_rendered_with_their_largest_s_files() {
    let with = |count: u64, files: &[&str]| {
        let mut held = profile((20, 0), 0, &[], unread(&[], &[]));
        held.cycles.possible = Possible {
            count,
            largest: Some(Listed::of(&paths(files))),
        };
        rendered(&held)
    };

    let one = with(1, &["a.py", "b.py"]);
    let four = with(4, &["c.py", "d.py", "e.py"]);

    assert!(
        one.contains("  1 cycle that only possible edges close, of 2 files:\n    a.py\n    b.py\n"),
        "{one}"
    );
    assert!(
        four.contains(
            "  4 cycles that only possible edges close, the largest of 3 files:\n    c.py\n    d.py\n    e.py\n"
        ),
        "{four}"
    );
}

/// A root given is rendered as given, and a project passed over for a stated root that holds no file names that root, though no command of this version gives a root: the rendering renders any profile that reads, whoever wrote it.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, read under `lib`, given, with `tools/pyproject.toml` passed over for its root `tools/src`, which holds no file, is rendered with no next action.
///
/// Expected behavior:
/// - the roots' lines are `lib, given` and, under `passed over:`, `tools/pyproject.toml, its root tools/src holds no file of the codebase`.
#[test]
fn a_root_given_and_a_project_passed_over_for_an_empty_root_are_rendered() {
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.used = Bounded::of(vec![UsedRoot {
        folder: "lib".to_owned(),
        source: RootSource::Given,
    }]);
    held.roots.passed_over = Bounded::of(vec![PassedOver {
        file: "tools/pyproject.toml".to_owned(),
        why: Why::EmptyRoot {
            root: "tools/src".to_owned(),
        },
    }]);

    let text = rendered(&held);

    assert!(
        text.contains(
            "  roots:\n    lib, given\n  passed over:\n    tools/pyproject.toml, its root tools/src holds no file of the codebase\n"
        ),
        "{text}"
    );
}
