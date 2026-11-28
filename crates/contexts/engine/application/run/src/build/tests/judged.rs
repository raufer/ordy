// SPDX-License-Identifier: MIT OR Apache-2.0
//! The path judged for a stated root, from a reading into the profile: a root dropped by a path that is not the root itself carries that path, and one dropped by itself carries none (1.32 of `docs/spec/graph.md`, 9.3 of `docs/spec/profile.md`).

use ports::{MemoryProjects, Reading, StatedRoot};

use super::{cycles, profile_of, reading_with};
use crate::engine::{Asked, InMemory};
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
    let by = |root: &str, judged: &str| StatedRoot::judged_by(root, judged).unwrap();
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

/// A root dropped for several paths judged is listed for each of them, from the graph to the published profile: the entries of one folder and one file stay apart.
///
/// Scenario: a tree holds `main.py` and `ext/notes.py`, with the top's `pyproject.toml`, which the reader reads as stating `ext` twice, judged by `ext/two` and then by `ext/one`, at neither of which a file stands. It is read and linked with no root given, and the profile is spelled for a program at `9.9.9`.
///
/// Expected behavior:
/// - the roots dropped are `ext` judged by `ext/two` and `ext` judged by `ext/one`, in the order stated, each with `pyproject.toml`;
/// - the published profile counts 2 roots dropped and names both, each with its `judged`, in the same order.
#[test]
fn a_root_dropped_for_two_paths_judged_is_listed_for_each_in_the_published_profile() {
    let by = |judged: &str| StatedRoot::judged_by("ext", judged).unwrap();
    let stated = Reading::Roots(vec![by("ext/two"), by("ext/one")]);
    let projects = MemoryProjects::new().with(b"[top]\n", stated);
    let read = reading_with(
        &[
            (b"ext/notes.py", "x = 1\n"),
            (b"main.py", "y = 2\n"),
            (b"pyproject.toml", "[top]\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();
    let engine = InMemory::new().with_profile(".", profile.clone());
    let spelled = crate::spell::profile(&engine, &Asked::here(), "9.9.9").unwrap();

    let dropped = |judged: &str| Dropped {
        folder: "ext".to_owned(),
        file: "pyproject.toml".to_owned(),
        judged: Some(judged.to_owned()),
    };
    assert_eq!(
        profile.roots().dropped(),
        [dropped("ext/two"), dropped("ext/one")]
    );
    let published: Vec<(&str, &str, Option<&str>)> = spelled
        .roots
        .dropped
        .items()
        .iter()
        .map(|root| {
            (
                root.folder.as_str(),
                root.file.as_str(),
                root.judged.as_deref(),
            )
        })
        .collect();
    assert_eq!(spelled.roots.dropped.total(), 2);
    assert_eq!(
        published,
        [
            ("ext", "pyproject.toml", Some("ext/two")),
            ("ext", "pyproject.toml", Some("ext/one")),
        ]
    );
}
