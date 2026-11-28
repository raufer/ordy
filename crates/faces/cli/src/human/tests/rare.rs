// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's lines that a profile of this version's own command rarely or never carries: cycles that only possible edges close, and a root given.

use formats::{Bounded, Listed, Outcome, Output, Possible, RootSource, UsedRoot};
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

/// A root given is rendered as given, though no command of this version gives a root: the rendering renders any profile that reads, whoever wrote it.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, read under `lib`, given, with no project listed, is rendered with no next action.
///
/// Expected behavior:
/// - the roots' lines are `roots:` and `lib, given`;
/// - no project is passed over;
/// - no project is listed.
#[test]
fn a_root_given_is_rendered_as_given() {
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.used = Bounded::of(vec![UsedRoot {
        folder: "lib".to_owned(),
        source: RootSource::Given,
    }]);
    held.roots.by_project = Bounded::of(Vec::new());

    let text = rendered(&held);

    assert!(text.contains("  roots:\n    lib, given\n"), "{text}");
    assert!(!text.contains("passed over"), "{text}");
    assert!(!text.contains("projects:"), "{text}");
}
