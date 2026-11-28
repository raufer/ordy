// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's list of the roots dropped.

use formats::{Bounded, DroppedRoot, Outcome, Output, RootSource, UsedRoot};
use serde_json::Map;

use super::made::{dropping, profile, project, top, unread};
use crate::render;

/// Returns a profile of 2 source files whose top holds no file and is rooted where inferred, with the project `con\rf`, rooted at its own folder, inferred, whose file states `dropped`, which is dropped.
fn dropped_by_a_project_beside_the_top(dropped: DroppedRoot) -> formats::Profile {
    let folder = UsedRoot {
        folder: "con\rf".to_owned(),
        source: RootSource::Inferred,
    };
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.used = Bounded::of(vec![top(), folder.clone()]);
    held.roots.by_project = Bounded::of(vec![
        project(None, vec![top()], Vec::new(), None),
        project(
            Some(&dropped.file),
            vec![folder],
            vec![dropped.clone()],
            None,
        ),
    ]);
    held.roots.dropped = Bounded::of(vec![dropped]);
    held
}

/// A root dropped is rendered where no root of the profile is stated: the list of the roots dropped is shown for what it holds, whatever the roots are.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, read under the top, inferred, since the one root that its `pyproject.toml` states, `lib`, is dropped, is rendered with no next action.
///
/// Expected behavior:
/// - the roots' lines are `roots:` and `., inferred`, and under them `dropped:` and `lib, stated by pyproject.toml, holds no file of the codebase`.
#[test]
fn a_root_dropped_is_rendered_where_no_root_is_stated() {
    let held = dropping(
        profile((2, 0), 0, &[], unread(&[], &[])),
        vec![DroppedRoot {
            folder: "lib".to_owned(),
            file: "pyproject.toml".to_owned(),
            judged: None,
        }],
    );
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

/// A root dropped by a path that is not the root itself is rendered with that path, which is what holds no file.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, read under the top, inferred, with two roots dropped, each stated by `pyproject.toml`: `data`, with `data/assets` as the path judged for it, and `gone`, with none, is rendered with no next action.
///
/// Expected behavior:
/// - under `dropped:`, the first line is `data, stated by pyproject.toml through data/assets, which holds no file of the codebase`, and the second `gone, stated by pyproject.toml, holds no file of the codebase`.
#[test]
fn a_root_dropped_is_rendered_with_the_path_judged_for_it() {
    let root = |folder: &str, judged: Option<&str>| DroppedRoot {
        folder: folder.to_owned(),
        file: "pyproject.toml".to_owned(),
        judged: judged.map(str::to_owned),
    };
    let held = dropping(
        profile((2, 0), 0, &[], unread(&[], &[])),
        vec![root("data", Some("data/assets")), root("gone", None)],
    );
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
            "  dropped:\n    data, stated by pyproject.toml through data/assets, which holds no file of the codebase\n    gone, stated by pyproject.toml, holds no file of the codebase\n"
        ),
        "{text}"
    );
}

/// A root dropped is rendered with its folder, its file and its path judged each written as a path is, a character that would move the terminal escaped: each is text of a repository's own file.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files is rendered with no next action, with one root dropped: the folder `li\u{1b}[2Jb`, stated by `con\rf/pyproject.toml`, judged by `li\u{1b}[2Jb/sh\nop`: the folder holds an escape character, the file's path a carriage return, and the path judged a line feed.
///
/// Expected behavior:
/// - the line under `dropped:` writes the escape character as `\u001b` in the folder and in the path judged, the carriage return as `\u000d` in the file, and the line feed as `\u000a` in the path judged;
/// - the text holds no escape character and no carriage return.
#[test]
fn a_root_dropped_is_rendered_with_each_of_its_three_texts_escaped() {
    let held = dropped_by_a_project_beside_the_top(DroppedRoot {
        folder: "li\u{1b}[2Jb".to_owned(),
        file: "con\rf/pyproject.toml".to_owned(),
        judged: Some("li\u{1b}[2Jb/sh\nop".to_owned()),
    });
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
            "  dropped:\n    li\\u001b[2Jb, stated by con\\u000df/pyproject.toml through li\\u001b[2Jb/sh\\u000aop, which holds no file of the codebase\n"
        ),
        "{text}"
    );
    assert!(!text.contains('\u{1b}') && !text.contains('\r'), "{text:?}");
}

/// A root dropped that carries no path judged is rendered with its folder and its file each written as a path is, a character that would move the terminal escaped.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files is rendered with no next action, with one root dropped and no path judged for it: the folder `li\u{1b}[2Jb`, stated by `con\rf/pyproject.toml`: the folder holds an escape character, and the file's path a carriage return.
///
/// Expected behavior:
/// - the line under `dropped:` writes the escape character as `\u001b` in the folder and the carriage return as `\u000d` in the file;
/// - the text holds no escape character and no carriage return.
#[test]
fn a_root_dropped_with_no_path_judged_is_rendered_with_its_folder_and_file_escaped() {
    let held = dropped_by_a_project_beside_the_top(DroppedRoot {
        folder: "li\u{1b}[2Jb".to_owned(),
        file: "con\rf/pyproject.toml".to_owned(),
        judged: None,
    });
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
            "  dropped:\n    li\\u001b[2Jb, stated by con\\u000df/pyproject.toml, holds no file of the codebase\n"
        ),
        "{text}"
    );
    assert!(!text.contains('\u{1b}') && !text.contains('\r'), "{text:?}");
}
