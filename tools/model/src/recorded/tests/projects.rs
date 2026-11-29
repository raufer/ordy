// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's projects read from its description by hand: which projects it has and in what order, which of them is a file's own, and the codebase that the model is given where no root is given.

use crate::written::{Found, Rooted};

use super::super::Tree;

/// Returns a tree of `roots`, then `last`, with `projects` and no file.
fn tree(roots: &[&str], last: &[&str], projects: &[(&str, &[&str])]) -> Tree {
    let owned =
        |words: &[&str]| -> Vec<String> { words.iter().map(|word| (*word).to_owned()).collect() };
    Tree {
        name: "by-hand".to_owned(),
        roots: owned(roots),
        last: owned(last),
        projects: projects
            .iter()
            .map(|(folder, gives)| ((*folder).to_owned(), owned(gives)))
            .collect(),
        files: Vec::new(),
        asked: Vec::new(),
    }
}

/// Returns the project of `folder` that gives `roots`, as
/// [`Tree::by_project`] returns one.
fn project(folder: &str, roots: &[&str]) -> (String, Vec<String>) {
    (
        folder.to_owned(),
        roots.iter().map(|root| (*root).to_owned()).collect(),
    )
}

/// A tree's projects are those that its description names, the top first and then by their folders, or each root as a project of its own.
///
/// Scenario: Two trees are described by hand. One names two projects, the inner one before the top: `inner`, which gives `inner/src`, and the top, which gives `lib` and then `inner/src`. The other names none, and has the roots `b` and `a`, and `d` last.
///
/// Expected behavior:
/// - the first tree's projects are the top and then `inner`, each with its roots in the order in which it gives them;
/// - the second's are `a`, `b` and `d`, each giving its own folder alone.
#[test]
fn a_tree_s_projects_are_those_described_the_top_first_or_each_root_its_own() {
    let described = tree(
        &["lib", "inner/src"],
        &[],
        &[("inner", &["inner/src"]), (".", &["lib", "inner/src"])],
    );
    let plain = tree(&["b", "a"], &["d"], &[]);

    assert_eq!(
        described.by_project(),
        [
            project(".", &["lib", "inner/src"]),
            project("inner", &["inner/src"])
        ]
    );
    assert_eq!(
        plain.by_project(),
        [
            project("a", &["a"]),
            project("b", &["b"]),
            project("d", &["d"])
        ]
    );
}

/// A file's own project is the deepest that it stands under, by whole folders, and none where no project holds it.
///
/// Scenario: A tree names the top's project and one inside it, `inner`; another names no project and has the roots `a` and `ab`.
///
/// Expected behavior:
/// - a file under `inner` is that project's, and a file beside it is the top's;
/// - in the second tree a file under `ab` is of the project `ab`, not of `a`, whose name its path only opens with;
/// - a file under `abc`, no root of the second tree, has no project, though its path opens with the name of each.
#[test]
fn a_file_s_own_project_is_the_deepest_that_it_stands_under() {
    let nested = tree(
        &[".", "inner"],
        &[],
        &[(".", &["."]), ("inner", &["inner"])],
    );
    let plain = tree(&["a", "ab"], &[], &[]);

    assert_eq!(nested.own("inner/pkg/t.py"), Some("inner".to_owned()));
    assert_eq!(nested.own("top.py"), Some(".".to_owned()));
    assert_eq!(plain.own("ab/u.py"), Some("ab".to_owned()));
    assert_eq!(plain.own("abc/u.py"), None);
}

/// Where no root is given, a tree is a codebase of its projects, each rooted as inferred where its one root is its own folder and as stated otherwise.
///
/// Scenario: A tree names three projects: `one`, which gives `one/src` and then `one/lib`; `three`, which gives `three/src` alone; and `two`, which gives its own folder. Another names none and has the roots `a` and, last, `d`. Each is taken as the codebase that the model reads where no root is given.
///
/// Expected behavior:
/// - of the first, the project `one` is rooted as stated at `one/src` and then `one/lib`, `three` as stated at `three/src` alone, and `two` as inferred at its own folder, in the order of their folders;
/// - of the second, `a` and `d` are each rooted as inferred at their own folder;
/// - no root is dropped in either.
#[test]
fn where_no_root_is_given_a_tree_is_a_codebase_of_its_projects() {
    let described = tree(
        &["one/src", "one/lib", "three/src"],
        &["two"],
        &[
            ("one", &["one/src", "one/lib"]),
            ("two", &["two"]),
            ("three", &["three/src"]),
        ],
    );
    let plain = tree(&["a"], &["d"], &[]);
    let inferred = |root: &str| {
        let rooted = Rooted::Inferred {
            root: root.to_owned(),
            dropped: Vec::new(),
        };
        (root.to_owned(), rooted)
    };
    let stated = |folder: &str, root: &str, more: &[&str]| {
        let rooted = Rooted::Stated {
            root: root.to_owned(),
            more: more.iter().map(|root| (*root).to_owned()).collect(),
            dropped: Vec::new(),
        };
        (folder.to_owned(), rooted)
    };

    let of_three = vec![
        stated("one", "one/src", &["one/lib"]),
        stated("three", "three/src", &[]),
        inferred("two"),
    ];
    assert_eq!(described.by_projects().found, Found::Projects(of_three));
    assert_eq!(
        plain.by_projects().found,
        Found::Projects(vec![inferred("a"), inferred("d")])
    );
}
