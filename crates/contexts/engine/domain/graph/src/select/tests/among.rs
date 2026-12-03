// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a path atom looks at: the run of ids that its text begins, found by binary search, and never every file of the graph (1.2 and 1.8 to 1.12 of `docs/spec/selector.md`).

use crate::select::among::{LOOKED, named};
use crate::{Builder, Graph, Head, Kind, Snapshot};

/// How many folders the graph has, and how many files each holds.
const FOLDERS: usize = 32;

/// Returns a graph of 1,024 files, 32 in each of the folders `f00` to
/// `f31`, each `m00.py` to `m31.py`, frozen.
fn snapshot() -> Snapshot {
    let mut builder = Builder::default();
    for folder in 0..FOLDERS {
        for file in 0..FOLDERS {
            builder.file(&format!("f{folder:02}/m{file:02}.py"), Kind::Source);
        }
    }
    builder.freeze().unwrap()
}

/// Returns the paths of the files that `path` names on `graph`, and how
/// many paths it looked at to find them.
fn asked<'graph>(graph: &Graph<'graph, Head>, path: &str) -> (Vec<&'graph str>, usize) {
    LOOKED.with(|looked| looked.set(0));
    let files = named(graph, path);
    let looked = LOOKED.with(std::cell::Cell::get);
    let paths = files.into_iter().filter_map(|file| graph.path(file));
    (paths.collect(), looked)
}

/// A path atom looks at the run of files that its text begins and a few binary searches, and not at the graph's other files.
///
/// Scenario: on a graph of 1,024 files in 32 folders of 32, a file, a folder, a glob under one folder, a glob over ten folders, a glob of no literal start, the top, a path that names nothing, and a file's own path with `/**` after it are asked.
///
/// Expected behavior:
/// - each names the files that it stands for, the last its file, for which `**` stands for no part;
/// - each looks at three binary searches of 11 paths over 1,024 files and one path more, 34, and a glob at the files of its run besides: 32 for one folder, 320 for ten;
/// - a path looks at no file of its run, and the top names every file looking at 34 paths at most;
/// - only a glob of no literal start looks at every file.
#[test]
fn a_path_atom_looks_at_its_run_of_files_and_not_at_the_graph() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let search = 3 * 11 + 1;

    let (file, file_looked) = asked(&graph, "f07/m03.py");
    let (folder, folder_looked) = asked(&graph, "f07");
    let (glob, glob_looked) = asked(&graph, "f07/*3.py");
    let (wide, wide_looked) = asked(&graph, "f0*/m03.py");
    let (anywhere, anywhere_looked) = asked(&graph, "*/m03.py");
    let (top, top_looked) = asked(&graph, "");
    let (none, none_looked) = asked(&graph, "f07/m03");
    let (itself, itself_looked) = asked(&graph, "f07/m03.py/**");

    assert_eq!(file, ["f07/m03.py"]);
    assert!(file_looked <= search, "{file_looked}");
    assert_eq!(folder.len(), 32);
    assert!(folder.iter().all(|path| path.starts_with("f07/")));
    assert!(folder_looked <= search, "{folder_looked}");
    assert_eq!(glob, ["f07/m03.py", "f07/m13.py", "f07/m23.py"]);
    assert!(glob_looked <= 32 + search, "{glob_looked}");
    assert_eq!(wide.len(), 10);
    assert!(wide_looked <= 320 + search, "{wide_looked}");
    assert_eq!(anywhere.len(), 32);
    assert!(anywhere_looked >= 1024, "{anywhere_looked}");
    assert_eq!(top.len(), 1024);
    assert!(top_looked <= search, "{top_looked}");
    assert_eq!(none, Vec::<&str>::new());
    assert!(none_looked <= search, "{none_looked}");
    assert_eq!(itself, ["f07/m03.py"]);
    assert!(itself_looked <= 1 + search, "{itself_looked}");
}
