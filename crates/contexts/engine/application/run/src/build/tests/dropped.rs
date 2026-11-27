// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stated roots dropped of a codebase of several projects: each named with the file that states it, a folder that two files state named for each, and none lost where another project is passed over (1.32 of `docs/spec/graph.md`, 9.3 of `docs/spec/profile.md`).

use ports::{MemoryProjects, Reading};

use super::{profile_of, reading_with};
use crate::profile::{Dropped, Passed, Root, Source, Why};

/// Returns the reading that states `folders`, in their order.
fn stating(folders: &[&str]) -> Reading {
    Reading::Roots(folders.iter().map(|folder| (*folder).to_owned()).collect())
}

/// Returns the root `folder` dropped, stated by `file`.
fn dropped(folder: &str, file: &str) -> Dropped {
    Dropped {
        folder: folder.to_owned(),
        file: file.to_owned(),
    }
}

/// Returns the root `folder`, stated by `file`.
fn stated(folder: &str, file: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Stated(file.to_owned()),
    }
}

/// Each root dropped is named with the file that states it, where two projects each drop one.
///
/// Scenario: a tree holds `a/lib/x.py` and `b/lib/y.py`, with `a/pyproject.toml`, which the reader reads as stating `a/lib` and `a/gone`, and `b/pyproject.toml`, read as stating `b/lib` and `b/missing`; no file stands under `a/gone` or `b/missing`. It is read and linked with no root given.
///
/// Expected behavior:
/// - the roots dropped are `a/gone`, stated by `a/pyproject.toml`, and then `b/missing`, stated by `b/pyproject.toml`: each by its own project's file;
/// - the roots are the top, inferred, `a/lib`, stated by `a/pyproject.toml`, and `b/lib`, stated by `b/pyproject.toml`.
#[test]
fn each_root_dropped_names_its_own_project_s_file() {
    let projects = MemoryProjects::new()
        .with(b"[a]\n", stating(&["a/lib", "a/gone"]))
        .with(b"[b]\n", stating(&["b/lib", "b/missing"]));
    let read = reading_with(
        &[
            (b"a/lib/x.py", "x = 1\n"),
            (b"a/pyproject.toml", "[a]\n"),
            (b"b/lib/y.py", "y = 2\n"),
            (b"b/pyproject.toml", "[b]\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    assert_eq!(
        profile.roots().dropped(),
        [
            dropped("a/gone", "a/pyproject.toml"),
            dropped("b/missing", "b/pyproject.toml"),
        ]
    );
    assert_eq!(
        profile.roots().used(),
        [
            Root {
                folder: ".".to_owned(),
                source: Source::Inferred,
            },
            stated("a/lib", "a/pyproject.toml"),
            stated("b/lib", "b/pyproject.toml"),
        ]
    );
}

/// A folder that two projects' files state and that holds no file is dropped for each of them, and listed once for each file.
///
/// Scenario: a tree holds `a/lib/x.py` and `b/lib/y.py`, with `a/pyproject.toml`, which the reader reads as stating `a/lib` and `shared`, and `b/pyproject.toml`, read as stating `shared` and `b/lib`; no file stands under `shared`. It is read and linked with no root given.
///
/// Expected behavior:
/// - the roots dropped are `shared`, stated by `a/pyproject.toml`, and `shared` again, stated by `b/pyproject.toml`, in the order of those files' paths.
#[test]
fn a_folder_dropped_from_two_files_is_listed_for_each() {
    let projects = MemoryProjects::new()
        .with(b"[a]\n", stating(&["a/lib", "shared"]))
        .with(b"[b]\n", stating(&["shared", "b/lib"]));
    let read = reading_with(
        &[
            (b"a/lib/x.py", "x = 1\n"),
            (b"a/pyproject.toml", "[a]\n"),
            (b"b/lib/y.py", "y = 2\n"),
            (b"b/pyproject.toml", "[b]\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    assert_eq!(
        profile.roots().dropped(),
        [
            dropped("shared", "a/pyproject.toml"),
            dropped("shared", "b/pyproject.toml"),
        ]
    );
}

/// A root dropped is listed where another project of the codebase is passed over: neither list takes from the other.
///
/// Scenario: a tree holds `app.py` and `svc/lib/x.py`, with the top's `pyproject.toml`, which the reader reads as of a form that is not read, and `svc/pyproject.toml`, read as stating `svc/lib` and `svc/gone`, under which no file stands. It is read and linked with no root given.
///
/// Expected behavior:
/// - the one project passed over is the top's, by `pyproject.toml`, for its form;
/// - the one root dropped is `svc/gone`, stated by `svc/pyproject.toml`;
/// - the roots are the top, inferred, and `svc/lib`, stated by `svc/pyproject.toml`.
#[test]
fn a_root_dropped_is_listed_where_another_project_is_passed_over() {
    let projects = MemoryProjects::new()
        .with(b"[top]\n", Reading::NotRead)
        .with(b"[svc]\n", stating(&["svc/lib", "svc/gone"]));
    let read = reading_with(
        &[
            (b"app.py", "x = 1\n"),
            (b"pyproject.toml", "[top]\n"),
            (b"svc/lib/x.py", "y = 2\n"),
            (b"svc/pyproject.toml", "[svc]\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    assert_eq!(
        profile.roots().passed(),
        [Passed {
            file: "pyproject.toml".to_owned(),
            why: Why::Form,
        }]
    );
    assert_eq!(
        profile.roots().dropped(),
        [dropped("svc/gone", "svc/pyproject.toml")]
    );
    assert_eq!(
        profile.roots().used(),
        [
            Root {
                folder: ".".to_owned(),
                source: Source::Inferred,
            },
            stated("svc/lib", "svc/pyproject.toml"),
        ]
    );
}
