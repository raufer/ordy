// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the walk of the tree enters, which names exist, and which hub is a
//! symbolic link.

use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::Tree;

/// The map of the tree, which a read of the tree needs.
const MAP: (&str, &str) = (
    "crates/map.toml",
    include_str!("../../../../../../../crates/map.toml"),
);

/// Holds that the tree of a machine that holds the map and `files` reads,
/// and returns it.
fn assert_read(files: &[(&'static str, &'static str)], stub: Stub) -> Tree {
    let mut held = vec![MAP];
    held.extend_from_slice(files);
    let stub = Stub {
        files: held,
        ..stub
    };
    Tree::read(&context(), &stub).unwrap_or_else(|failed| panic!("{failed}"))
}

/// The walk enters a folder whose name opens with a dot, and never git's own store or what a build or a run leaves behind.
///
/// Scenario: a hub stands at the top, in `.github`, in `.agents/skills`, in `.git/hooks`, in `target`, in `crates/target`, in `node_modules` and in `tools/__pycache__`; `.github` holds a workflow too.
///
/// Expected behavior:
/// - the tree reads with no failed tool;
/// - the hubs at the top, in `.github` and in `.agents/skills` are read;
/// - the five others are not, and nothing under those folders is among the paths that the walk met;
/// - the workflow under `.github` is among them.
#[test]
fn the_walk_enters_a_dot_folder_and_never_git_s_store_or_a_build_s_output() {
    let hub = "A hub.\n";
    let tree = assert_read(
        &[
            ("AGENTS.md", hub),
            (".github/AGENTS.md", hub),
            (".github/workflows/ci.yml", "name: ci\n"),
            (".agents/skills/AGENTS.md", hub),
            (".git/hooks/AGENTS.md", hub),
            ("target/AGENTS.md", hub),
            ("crates/target/AGENTS.md", hub),
            ("node_modules/AGENTS.md", hub),
            ("tools/__pycache__/AGENTS.md", hub),
        ],
        Stub::default(),
    );

    let hubs: Vec<&str> = tree.hubs.keys().map(String::as_str).collect();

    assert_eq!(hubs, ["", ".agents/skills", ".github"]);
    for left_out in [
        ".git",
        ".git/hooks",
        "target",
        "crates/target",
        "node_modules",
        "tools/__pycache__",
    ] {
        assert!(!tree.entries.contains(left_out), "{left_out}");
    }
    assert!(tree.entries.contains(".github/workflows/ci.yml"));
}

/// The walk ends thirty-two folders down, so that a loop of links ends.
///
/// Scenario: a file lies thirty-two folders below the top, and another thirty-three folders below it.
///
/// Expected behavior:
/// - the tree reads with no failed tool;
/// - the file thirty-two folders down is among the paths that the walk met;
/// - the file thirty-three folders down is not.
#[test]
fn the_walk_ends_thirty_two_folders_down() {
    let met = "d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/x.md";
    let unmet = "d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/x.md";

    let tree = assert_read(&[(met, "x\n"), (unmet, "x\n")], Stub::default());

    assert!(tree.entries.contains(met));
    assert!(!tree.entries.contains(unmet));
}

/// A path exists when the walk met it, by that very name, and the top always does.
///
/// Scenario: a machine that reads a file whatever the case of the name asked for, and lists each name as it is. It holds `docs/spec/output.md`, and `target/doc/index.html` in a folder that the walk does not enter.
///
/// Expected behavior:
/// - the tree reads with no failed tool;
/// - the file, its folder, and the folder written with its `/` exist, and so does the top, written as nothing or as `/`;
/// - the file under `target` exists, though the walk did not meet it: each folder on the way lists it;
/// - a name in another case does not exist, in a folder that the walk met or in one that it did not, though the machine would read the file by it;
/// - a path that nothing lists does not exist.
#[test]
fn a_path_exists_by_the_very_name_that_its_folder_lists() {
    let files = [
        ("docs/spec/output.md", "A page.\n"),
        ("target/doc/index.html", "A page.\n"),
    ];
    let folding = || Stub {
        folds_case: true,
        ..Stub::default()
    };
    let tree = assert_read(&files, folding());
    let machine = Stub {
        files: files.to_vec(),
        ..folding()
    };
    let exists = |path: &str| tree.exists(&context(), &machine, path);

    for path in [
        "docs/spec/output.md",
        "docs/spec",
        "docs/spec/",
        "",
        "/",
        "target/doc/index.html",
        "target/doc/",
    ] {
        assert!(exists(path), "{path}");
    }
    for path in [
        "docs/spec/OUTPUT.md",
        "docs/SPEC/output.md",
        "Docs/spec/output.md",
        "target/doc/INDEX.html",
        "target/DOC/index.html",
        "docs/spec/gone.md",
        "docs/gone/",
        "spec",
    ] {
        assert!(!exists(path), "{path}");
    }
}

/// A hub that is a symbolic link is named as one, and is read through the link.
///
/// Scenario: the hubs at the top and in `tools` are files, and the machine says that the hub of `tools` is a symbolic link; a file beside it that is no hub is a link too.
///
/// Expected behavior:
/// - the tree reads with no failed tool;
/// - both hubs are read, with their text;
/// - the hub of `tools` is the one hub named as a link.
#[test]
fn a_hub_that_is_a_symbolic_link_is_named_as_one() {
    let tree = assert_read(
        &[
            ("AGENTS.md", "The tree.\n"),
            ("tools/AGENTS.md", "The tools.\n"),
            ("tools/notes.md", "Notes.\n"),
        ],
        Stub {
            links: vec!["tools/AGENTS.md", "tools/notes.md"],
            ..Stub::default()
        },
    );

    let links: Vec<&str> = tree.links.iter().map(String::as_str).collect();

    assert_eq!(links, ["tools"]);
    assert_eq!(
        tree.hubs.get("tools").map(String::as_str),
        Some("The tools.\n")
    );
    assert_eq!(tree.hubs.get("").map(String::as_str), Some("The tree.\n"));
}
