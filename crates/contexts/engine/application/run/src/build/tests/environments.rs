// SPDX-License-Identifier: MIT OR Apache-2.0
//! An environment, a folder beneath the top that holds `pyvenv.cfg`, is not read: no file under it is the codebase's, no `pyproject.toml` under it a project's, and nothing under it is left out on its own (1.80 of `docs/spec/graph.md`; 5.13 of `docs/spec/profile.md`).

use ports::{MemoryParser, MemoryProjects, MemoryTree, Revision};

use super::{NO_CACHE, at, blank};
use crate::build::{Threads, read};

/// An environment is left out by its folder, the outermost alone, and nothing under it is read; a `pyvenv.cfg` at the top makes no environment.
///
/// Scenario: a tree holds `app.py` and a `pyvenv.cfg` at its top; the environment `venv`, with a module, a `pyproject.toml`, a file whose name is no UTF-8, a nested tree, a link that leads outside, and the environment `venv/inner` inside it; and the environment `tools/env` with a module.
///
/// Expected behavior:
/// - the environments left out are `tools/env` and `venv`, in the order of their paths, and `venv/inner` is not among them;
/// - the codebase's one file is `app.py`, and it has no project;
/// - no file whose name is no text, nested tree or link is left out on its own.
#[test]
fn an_environment_is_left_out_by_its_folder_and_nothing_under_it_is_read() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"app.py"), "x = 1\n")
        .and_then(|tree| tree.with_file(at(b"pyvenv.cfg"), "home = /usr\n"))
        .and_then(|tree| tree.with_file(at(b"venv/pyvenv.cfg"), "home = /usr\n"))
        .and_then(|tree| tree.with_file(at(b"venv/lib/site.py"), "y = 1\n"))
        .and_then(|tree| tree.with_file(at(b"venv/pyproject.toml"), "[project]\n"))
        .and_then(|tree| tree.with_file(at(b"venv/lib/odd\xff.py"), "z = 1\n"))
        .and_then(|tree| tree.with_nested(at(b"venv/src/kit")))
        .and_then(|tree| tree.with_link(at(b"venv/bin/python"), "/usr/bin/python3"))
        .and_then(|tree| tree.with_file(at(b"venv/inner/pyvenv.cfg"), "home = /usr\n"))
        .and_then(|tree| tree.with_file(at(b"venv/inner/x.py"), "w = 1\n"))
        .and_then(|tree| tree.with_file(at(b"tools/env/pyvenv.cfg"), "home = /usr\n"))
        .and_then(|tree| tree.with_file(at(b"tools/env/run.py"), "v = 1\n"))
        .unwrap();

    let read = read(
        &tree,
        &MemoryParser::new(blank()),
        &MemoryProjects::new(),
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    assert_eq!(read.left_out.environments(), ["tools/env", "venv"]);
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(files, ["app.py"]);
    assert_eq!(read.projects.len(), 0);
    let left = &read.left_out;
    let others = (
        left.not_text().len(),
        left.nested().len(),
        left.links().len(),
    );
    assert_eq!(others, (0, 0, 0));
}
