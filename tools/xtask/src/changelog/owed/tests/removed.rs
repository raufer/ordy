// SPDX-License-Identifier: MIT OR Apache-2.0
//! The findings of what a change removes: a row of the table, with and
//! without the file that waited for its surface, and a file of `changes/`.

use super::{fix, owed, read, said, table};
use crate::changelog::base::Base;
use crate::changelog::form::Said;
use crate::changelog::owed::{Files, findings, released};

/// A row that a change removes owes a file of the kind `removed` that names
/// it.
///
/// Scenario: the base's table holds `output.v1` and `importa describe`, and
/// the tree's holds `output.v1` alone. The change brings nothing; a file of
/// the kind `changed` that names the surface that left; and a file of the
/// kind `removed` that names it.
///
/// Expected behavior:
/// - with nothing brought: one finding, at line 1 of the table, which says
///   that the change removes the surface and names the kind `removed`;
/// - with a file of the kind `changed`: the same finding;
/// - with a file of the kind `removed`: no finding.
#[test]
fn a_row_that_a_change_removes_owes_a_file_of_the_kind_removed_that_names_it() {
    let now = read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n",
    );
    let was = Base {
        rows: Some(table().rows),
        ..Base::default()
    };
    let finding = format!(
        "[CHANGE-002] tools/xtask/surfaces.toml:1: The change against `main` removes the surface `importa describe` from the table, and no file under `changes/` that it adds, or whose words it alters, is of the kind `removed` and names that surface. — fix: {}",
        fix("importa describe", "`kind = \"removed\"`")
    );

    assert_eq!(owed(&[], &now, &was, &[]), [finding.as_str()]);
    assert_eq!(
        owed(
            &[],
            &now,
            &was,
            &[said("changed", "importa describe", "The tree.")]
        ),
        [finding.as_str()]
    );
    assert_eq!(
        owed(
            &[],
            &now,
            &was,
            &[said("removed", "importa describe", "The tree.")]
        ),
        [""; 0]
    );
}

/// A row removed under whose name nothing was released owes no file of the
/// kind `removed`.
///
/// Scenario: the base's table holds `output.v1` and `importa describe`, and
/// the tree's holds `output.v1` alone. The change brings no file. It is
/// judged twice: where `importa describe` is a surface under whose name
/// nothing was released; and where no surface is.
///
/// Expected behavior:
/// - where nothing was released under the name: no finding;
/// - otherwise: one finding, at line 1 of the table, for the surface
///   removed.
#[test]
fn a_row_removed_under_whose_name_nothing_was_released_owes_no_file_of_the_kind_removed() {
    let now = read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n",
    );
    let was = Base {
        rows: Some(table().rows),
        ..Base::default()
    };
    let judged = |unreleased: Vec<&str>| {
        let done = Files {
            brought: Vec::new(),
            removed: Vec::new(),
            unreleased,
            waiting: Vec::new(),
        };
        findings("main", &[], &now, &was, &done)
            .iter()
            .map(|finding| format!("{}:{}", finding.path, finding.line))
            .collect::<Vec<String>>()
    };

    assert_eq!(judged(vec!["importa describe"]), Vec::<String>::new());
    assert_eq!(judged(Vec::new()), ["tools/xtask/surfaces.toml:1"]);
}

/// A row removed whose file of the kind `added` still waits is a finding at
/// that file, which says to remove it or to rewrite it.
///
/// Scenario: the base's table holds `output.v1` and `importa describe`, and
/// the tree's holds `output.v1` alone. `changes/describe-command.toml`, of
/// the kind `added`, still names `importa describe`, and the change did not
/// touch it. The change brings nothing; then it brings a file of the kind
/// `removed` that names the surface.
///
/// Expected behavior:
/// - with nothing brought: one `CHANGE-002` finding at line 1 of the waiting
///   file, which says that the file still waits for the surface, and to
///   remove it or rewrite it, since no file of the kind `removed` is owed;
/// - with a file of the kind `removed`: the same finding, since nothing was
///   released under the name.
#[test]
fn a_row_removed_whose_file_of_the_kind_added_still_waits_is_a_finding_at_that_file() {
    let now = read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n",
    );
    let was = Base {
        rows: Some(table().rows),
        ..Base::default()
    };
    let removal = said("removed", "importa describe", "The command is gone.");
    let judged = |brought: Vec<(&str, &Said)>| {
        let done = Files {
            brought,
            removed: Vec::new(),
            unreleased: Vec::new(),
            waiting: vec![("importa describe", "changes/describe-command.toml")],
        };
        findings("main", &[], &now, &was, &done)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
    };
    let finding = "[CHANGE-002] changes/describe-command.toml:1: The change against `main` removes the surface `importa describe` from the table, and this file of the kind `added` still waits for it. — fix: Remove this file, or rewrite it to name only the surfaces that stay; nothing was released under the name, so no file of the kind `removed` is owed.";

    assert_eq!(judged(Vec::new()), [finding]);
    assert_eq!(
        judged(vec![("changes/command-removed.toml", &removal)]),
        [finding]
    );
}

/// Of two rows removed, the one whose file of the kind `added` waits is
/// told of that file, and the other owes its file of the kind `removed`.
///
/// Scenario: the base's table holds `output.v1`, `importa describe` and
/// `registry.v1`, and the tree's holds `output.v1` alone. A file of the
/// kind `added` still waits for `importa describe`, and none for
/// `registry.v1`. The change brings nothing.
///
/// Expected behavior:
/// - two findings, in the order of the base's rows: one at line 1 of the
///   waiting file, for `importa describe`; and one at line 1 of the table,
///   which says that the change removes `registry.v1` and names the kind
///   `removed`.
#[test]
fn of_two_rows_removed_the_one_whose_file_waits_is_told_of_it_and_the_other_owes_a_removal() {
    let now = read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n",
    );
    let mut rows = table().rows;
    rows.extend(
        read(
            "[[surface]]\nname = \"registry.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/registry.v1.json\"]\n",
        )
        .rows,
    );
    let was = Base {
        rows: Some(rows),
        ..Base::default()
    };
    let done = Files {
        brought: Vec::new(),
        removed: Vec::new(),
        unreleased: Vec::new(),
        waiting: vec![("importa describe", "changes/describe-command.toml")],
    };

    let found: Vec<String> = findings("main", &[], &now, &was, &done)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[CHANGE-002] changes/describe-command.toml:1: The change against `main` removes the surface `importa describe` from the table, and this file of the kind `added` still waits for it. — fix: Remove this file, or rewrite it to name only the surfaces that stay; nothing was released under the name, so no file of the kind `removed` is owed.".to_owned(),
            format!(
                "[CHANGE-002] tools/xtask/surfaces.toml:1: The change against `main` removes the surface `registry.v1` from the table, and no file under `changes/` that it adds, or whose words it alters, is of the kind `removed` and names that surface. — fix: {}",
                fix("registry.v1", "`kind = \"removed\"`")
            ),
        ]
    );
}

/// A file of `changes/` that a change removes is a finding at the file.
///
/// Scenario: what the change does to `changes/` holds one removed file,
/// `changes/waiting.toml`, and nothing brought; no surface's file is
/// touched.
///
/// Expected behavior:
/// - one `CHANGE-002` finding at line 1 of the removed file, which says
///   that it waits for a release and to restore it.
#[test]
fn a_file_of_changes_that_a_change_removes_is_a_finding_at_the_file() {
    let done = Files {
        brought: Vec::new(),
        removed: vec!["changes/waiting.toml"],
        unreleased: Vec::new(),
        waiting: Vec::new(),
    };

    let found: Vec<String> = findings("main", &[], &table(), &Base::default(), &done)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[CHANGE-002] changes/waiting.toml:1: The change against `main` removes this file, which waits for the release that gathers it. — fix: Restore the file; where it says too little or too much, alter its `text` and its `surfaces`. A file leaves `changes/` in a release, or with the rows of the surfaces that it alone added."
        ]
    );
}

/// The removal of a file that a release gathered is the release's, and no finding.
///
/// Scenario: a change removes two files of `changes/`, `a.toml` and `b.toml`, each of which waited at the base. The entries of the changed set hold: nothing; then the change `a` with what `a.toml` said; then `a` with another text; then what `a.toml` said under the name `c`.
///
/// Expected behavior:
/// - with nothing gathered, both removals stay;
/// - with `a` gathered as it was said, the removal of `b.toml` alone stays;
/// - with `a` gathered under another text, or what it said gathered under another name, both removals stay.
#[test]
fn the_removal_of_a_file_that_a_release_gathered_is_the_release_s() {
    let a = said("added", "output.v1", "The line is printed.");
    let was = Base {
        said: [
            ("changes/a.toml".to_owned(), a.clone()),
            (
                "changes/b.toml".to_owned(),
                said("fixed", "output.v1", "A refusal names its option."),
            ),
        ]
        .into_iter()
        .collect(),
        ..Base::default()
    };
    let removed = |gathered: &[(String, Said)]| {
        let files = Files {
            removed: vec!["changes/a.toml", "changes/b.toml"],
            ..Files::default()
        };
        released(files, &was, gathered).removed
    };
    let both = ["changes/a.toml", "changes/b.toml"];

    assert_eq!(removed(&[]), both);
    assert_eq!(
        removed(&[("changes/a.toml".to_owned(), a.clone())]),
        ["changes/b.toml"]
    );
    assert_eq!(
        removed(&[(
            "changes/a.toml".to_owned(),
            said("added", "output.v1", "The line was printed.")
        )]),
        both
    );
    assert_eq!(removed(&[("changes/c.toml".to_owned(), a)]), both);
}
