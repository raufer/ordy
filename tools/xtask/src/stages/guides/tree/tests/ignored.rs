// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree is what git holds: a path that git ignores is no part of it,
//! where git names no repository nothing is ignored, and inside a
//! repository a listing that fails is the tool's failure.

use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::Tree;

/// The map of the tree, which a read of the tree needs.
const MAP: (&str, &str) = (
    "crates/map.toml",
    include_str!("../../../../../../../crates/map.toml"),
);

/// The files of a tree whose Python member holds a virtual environment, and
/// whose pages hold the log of a run.
const FILES: [(&str, &str); 8] = [
    MAP,
    ("AGENTS.md", "The tree.\n"),
    ("python/AGENTS.md", "The member.\n"),
    ("python/src/held.py", "HELD = 1\n"),
    (
        "python/.venv/lib/pkg/AGENTS.md",
        "A hub of another project.\n",
    ),
    ("python/.venv/lib/pkg/mod.py", "IGNORED = 1\n"),
    ("docs/page.md", "A page.\n"),
    ("docs/run.log", "A run.\n"),
];

/// A path that git ignores is no part of the tree: the walk leaves it out, no hub is read under it, and it does not exist.
///
/// Scenario: a tree in a git repository holds a hub at the top and in `python`, a source and a page, and beside them a virtual environment under `python/.venv`, with a hub and a source of another project, and the log of a run among the pages. Git, asked for the paths that it ignores, names the log and the environment's folder, whole.
///
/// Expected behavior:
/// - the hubs read are the top's and the member's, and the one under the environment is not;
/// - the source and the page are among the paths that the walk met; the log, the environment's folder and the source under it are not;
/// - the log, the environment's folder and the source under it do not exist, though each folder on the way lists them; the page and the source do.
#[test]
fn a_path_that_git_ignores_is_no_part_of_the_tree() {
    let machine = Stub {
        files: FILES.to_vec(),
        git: vec![
            ("git rev-parse --show-toplevel", "/r\n"),
            (
                "git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory",
                "docs/run.log\0python/.venv/\0",
            ),
        ],
        ..Stub::default()
    };

    let tree = Tree::read(&context(), &machine).unwrap_or_else(|failed| panic!("{failed}"));

    let hubs: Vec<&str> = tree.hubs.keys().map(String::as_str).collect();
    assert_eq!(hubs, ["", "python"]);
    for met in ["python/src/held.py", "docs/page.md"] {
        assert!(tree.entries.contains(met), "{met}");
        assert!(tree.exists(&context(), &machine, met), "{met}");
    }
    for ignored in [
        "docs/run.log",
        "python/.venv",
        "python/.venv/lib/pkg/mod.py",
    ] {
        assert!(!tree.entries.contains(ignored), "{ignored}");
        assert!(!tree.exists(&context(), &machine, ignored), "{ignored}");
    }
    assert!(!tree.exists(&context(), &machine, "python/.venv/"));
}

/// Where git names no repository, nothing is ignored, the disk is the tree, and git is asked for no listing.
///
/// Scenario: the same files, on a machine where git answers no question of a repository, though it would name the environment's folder as ignored if the listing were asked.
///
/// Expected behavior:
/// - the hub under the environment is read beside the two others;
/// - the log and the source under the environment are among the paths that the walk met, and exist.
#[test]
fn where_git_names_no_repository_nothing_is_ignored() {
    let machine = Stub {
        files: FILES.to_vec(),
        git: vec![(
            "git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory",
            "docs/run.log\0python/.venv/\0",
        )],
        ..Stub::default()
    };

    let tree = Tree::read(&context(), &machine).unwrap_or_else(|failed| panic!("{failed}"));

    let hubs: Vec<&str> = tree.hubs.keys().map(String::as_str).collect();
    assert_eq!(hubs, ["", "python", "python/.venv/lib/pkg"]);
    for met in ["docs/run.log", "python/.venv/lib/pkg/mod.py"] {
        assert!(tree.entries.contains(met), "{met}");
        assert!(tree.exists(&context(), &machine, met), "{met}");
    }
}

/// Inside a repository, a listing that cannot be had is git's failure, and no tree is read in which nothing is ignored.
///
/// Scenario: the same files, on a machine where git names a repository at the root and cannot be started for the listing of what it ignores.
///
/// Expected behavior:
/// - the read of the tree fails with a failure of `git`, which names the whole command, that the program was not found, and the command to run alone.
#[test]
fn inside_a_repository_a_listing_that_fails_is_git_s_failure() {
    let machine = Stub {
        files: FILES.to_vec(),
        git: vec![("git rev-parse --show-toplevel", "/r\n")],
        ..Stub::default()
    };

    let failed = Tree::read(&context(), &machine).map(|tree| tree.entries.len());

    assert_eq!(
        failed.map_err(|failed| failed.to_string()),
        Err("tool `git` failed: `git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory` failed while the paths that git ignores were read. The program `git` was not found on `PATH`. — fix: Run `git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory` in the repository to read its error, and correct what stops it.".to_owned())
    );
}
