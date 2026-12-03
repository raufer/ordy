// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands beside a project's file where projects stand in one another's folders and beside folders whose names begin with theirs, and the paths that a project's file is read with.

use ports::{Beside, MemoryParser, MemoryProjects, MemoryTree, Revision};

use super::{NO_CACHE, Recording, Threads, at, blank, read};

/// What stands beside a project's file is what stands in that project's own folder: nothing of a project nested in it, of the folder that holds it, or of a folder whose name only begins with its own.
///
/// Scenario: a tree holds three projects, `app`, `apps` and, inside it, `apps/web`, each with its `pyproject.toml`, and no project at its top: `app/main.py`; `apps/setup.cfg`; `apps/web/setup.py` and `apps/web/static/setup.cfg`; and, in folders that are no project, `apps-old/setup.py` and `ap/tox.ini`. It is read with a reader that keeps what it is asked.
///
/// Expected behavior:
/// - the reader is asked of the three projects and of no other folder;
/// - beside the file of `app` stands `main.py` alone, though the paths of `apps` and of `apps-old` begin with `app`;
/// - beside the file of `apps` stands `setup.cfg` alone: nothing of the project `apps/web` inside it, and nothing of `apps-old`;
/// - beside the file of `apps/web` stands `setup.py` alone: nothing of its folder `static`, and nothing of `apps`, which holds it.
#[test]
fn what_stands_beside_a_project_s_file_is_of_its_own_folder_alone() {
    let files: [&[u8]; 9] = [
        b"ap/tox.ini",
        b"app/main.py",
        b"app/pyproject.toml",
        b"apps-old/setup.py",
        b"apps/pyproject.toml",
        b"apps/setup.cfg",
        b"apps/web/pyproject.toml",
        b"apps/web/setup.py",
        b"apps/web/static/setup.cfg",
    ];
    let mut tree = MemoryTree::new(Revision::Working);
    for path in files {
        tree = tree.with_file(at(path), "x = 1\n").unwrap();
    }
    let recording = Recording::of(MemoryProjects::new());

    read(
        &tree,
        &MemoryParser::new(blank()),
        &recording,
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    let mut beside = recording.beside.into_inner();
    beside.sort_by(|one, other| one.0.cmp(&other.0));
    let alone = |folder: &str, name: &str| (folder.to_owned(), vec![Beside::File(name.to_owned())]);
    assert_eq!(
        beside
            .iter()
            .map(|(folder, _)| folder.as_str())
            .collect::<Vec<_>>(),
        ["app", "apps", "apps/web"]
    );
    assert_eq!(beside.first(), Some(&alone("app", "main.py")));
    assert_eq!(beside.get(1), Some(&alone("apps", "setup.cfg")));
    assert_eq!(beside.get(2), Some(&alone("apps/web", "setup.py")));
}

/// The paths of the tree's files that a project's file is read with are those whose path is text: a nested tree, and a file whose path is no text, are none of them.
///
/// Scenario: a tree holds `pyproject.toml` and `app.py`; the nested tree `vendor`; and `odd\xff.py`, named by a byte that is no UTF-8. It is read with a reader that keeps what it is asked.
///
/// Expected behavior:
/// - the reader is asked once, of `.`, with the paths `app.py` and `pyproject.toml` alone.
#[test]
fn the_paths_beside_a_project_s_file_are_the_tree_s_files_whose_path_is_text() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"pyproject.toml"), "[top]\n")
        .and_then(|tree| tree.with_file(at(b"app.py"), "x = 1\n"))
        .and_then(|tree| tree.with_nested(at(b"vendor")))
        .and_then(|tree| tree.with_file(at(b"odd\xff.py"), "y = 2\n"))
        .unwrap();
    let recording = Recording::of(MemoryProjects::new());

    read(
        &tree,
        &MemoryParser::new(blank()),
        &recording,
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    let beside = vec!["app.py".to_owned(), "pyproject.toml".to_owned()];
    assert_eq!(recording.asked.into_inner(), [(".".to_owned(), beside)]);
}
