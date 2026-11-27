// SPDX-License-Identifier: MIT OR Apache-2.0
//! The path judged for a stated root, from a reading into the profile: a root dropped by a path that is not the root itself carries that path, and one dropped by itself carries none (1.32 of `docs/spec/graph.md`, 9.3 of `docs/spec/profile.md`).

use ports::{MemoryProjects, Reading, StatedRoot};

use super::{cycles, profile_of, reading_with};
use crate::profile::{Dropped, Root, Source};

/// A root that a reading states with a path judged under it is dropped where that path holds no file, though a file stands under the root, and the profile names the path; a root dropped by itself names none.
///
/// Scenario: a tree holds `data/tool.py`, `app.py`, which imports `tool`, and `lib/shop/a.py` and `lib/shop/b.py`, which import `shop.b` and `shop.a`, with the top's `pyproject.toml`, which the reader reads as stating `data`, judged by `data/assets`; `lib`, judged by `lib/shop`; and `gone`, judged by itself. No file stands under `data/assets` or under `gone`. It is read and linked with no root given.
///
/// Expected behavior:
/// - the one root is `lib`, stated by `pyproject.toml`: its path judged, `lib/shop`, holds a file;
/// - the roots dropped are `data`, with `data/assets` as the path judged, and `gone`, with none, in the order stated;
/// - the one cycle holds `lib/shop/a.py` and `lib/shop/b.py`, read under `lib`.
#[test]
fn a_root_dropped_by_a_path_under_it_is_named_with_that_path() {
    let by = |root: &str, judged: &str| StatedRoot {
        root: root.to_owned(),
        judged: judged.to_owned(),
    };
    let stated = Reading::Roots(vec![
        by("data", "data/assets"),
        by("lib", "lib/shop"),
        StatedRoot::itself("gone"),
    ]);
    let projects = MemoryProjects::new().with(b"[top]\n", stated);
    let read = reading_with(
        &[
            (b"app.py", "import tool\n"),
            (b"data/tool.py", "x = 1\n"),
            (b"lib/shop/a.py", "import shop.b\n"),
            (b"lib/shop/b.py", "import shop.a\n"),
            (b"pyproject.toml", "[top]\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    let file = || "pyproject.toml".to_owned();
    assert_eq!(
        profile.roots().used(),
        [Root {
            folder: "lib".to_owned(),
            source: Source::Stated(file()),
        }]
    );
    assert_eq!(
        profile.roots().dropped(),
        [
            Dropped {
                folder: "data".to_owned(),
                file: file(),
                judged: Some("data/assets".to_owned()),
            },
            Dropped {
                folder: "gone".to_owned(),
                file: file(),
                judged: None,
            },
        ]
    );
    assert_eq!(
        cycles(&read, &[]),
        Ok(vec![vec![
            "lib/shop/a.py".to_owned(),
            "lib/shop/b.py".to_owned()
        ]])
    );
}
