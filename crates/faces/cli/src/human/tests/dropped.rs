// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's list of the roots dropped.

use formats::{Bounded, DroppedRoot, Outcome, Output};
use serde_json::Map;

use super::made::{profile, unread};
use crate::render;

/// A root dropped is rendered where no root of the profile is stated: the list of the roots dropped is shown for what it holds, whatever the roots are.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, read under the top, inferred, since the one root that its `pyproject.toml` states, `lib`, is dropped, is rendered with no next action.
///
/// Expected behavior:
/// - the roots' lines are `roots:` and `., inferred`, and under them `dropped:` and `lib, stated by pyproject.toml, holds no file of the codebase`.
#[test]
fn a_root_dropped_is_rendered_where_no_root_is_stated() {
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.dropped = Bounded::of(vec![DroppedRoot {
        folder: "lib".to_owned(),
        file: "pyproject.toml".to_owned(),
        judged: None,
    }]);
    let output = Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: held.value(),
        },
        Vec::new(),
    );

    let text = render(&output);

    assert!(
        text.contains(
            "  roots:\n    ., inferred\n  dropped:\n    lib, stated by pyproject.toml, holds no file of the codebase\n"
        ),
        "{text}"
    );
}

/// A root dropped by a path that is not the root itself is rendered with that path, which is what holds no file.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, read under the top, inferred, with two roots dropped, each stated by `pyproject.toml`: `data`, with `data/assets` as the path judged for it, and `gone`, with none, is rendered with no next action.
///
/// Expected behavior:
/// - under `dropped:`, the first line is `data, stated by pyproject.toml through data/assets, which holds no file of the codebase`, and the second `gone, stated by pyproject.toml, holds no file of the codebase`.
#[test]
fn a_root_dropped_is_rendered_with_the_path_judged_for_it() {
    let root = |folder: &str, judged: Option<&str>| DroppedRoot {
        folder: folder.to_owned(),
        file: "pyproject.toml".to_owned(),
        judged: judged.map(str::to_owned),
    };
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.dropped = Bounded::of(vec![root("data", Some("data/assets")), root("gone", None)]);
    let output = Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: held.value(),
        },
        Vec::new(),
    );

    let text = render(&output);

    assert!(
        text.contains(
            "  dropped:\n    data, stated by pyproject.toml through data/assets, which holds no file of the codebase\n    gone, stated by pyproject.toml, holds no file of the codebase\n"
        ),
        "{text}"
    );
}
