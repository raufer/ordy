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
