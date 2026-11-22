// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files of `changes/` a change brings, and which it removes.

use std::collections::BTreeSet;

use super::given::{kept, removed, said};
use crate::changelog::base::Base;
use crate::changelog::form::Said;
use crate::changelog::owed::files;

/// A change brings a file of `changes/` that it adds, and not one that
/// waits untouched.
///
/// Scenario: `changes/` holds two files; the changed set holds the first,
/// which the base does not hold, and not the second.
///
/// Expected behavior:
/// - the change brings the first file alone, with what it says;
/// - it removes none.
#[test]
fn a_change_brings_a_file_that_it_adds_and_not_one_that_waits_untouched() {
    let tree = [
        (
            "changes/a-field.toml".to_owned(),
            said("added", "output.v1", "A field."),
        ),
        (
            "changes/waiting.toml".to_owned(),
            said("added", "output.v1", "The line."),
        ),
    ];
    let paths = [kept("changes/a-field.toml")];

    let done = files(&paths, &tree, &Base::default(), &[]);

    assert_eq!(done.brought, [("changes/a-field.toml", &tree[0].1)]);
    assert_eq!(done.removed, Vec::<&str>::new());
}

/// A change brings a waiting file when it alters what the file says, in any
/// of its four keys, and not when the words stand.
///
/// Scenario: `changes/waiting.toml` is in the changed set and the base
/// holds it. It is read six times: saying what the base's file said; with
/// another kind; with `breaks` true; with another surface; with another
/// text; and saying what the base's said where the base's file is not read,
/// as it would be were it no TOML.
///
/// Expected behavior:
/// - with the words of the base, the change brings nothing;
/// - with another kind, another `breaks`, another surface or another text,
///   it brings the file;
/// - where the base's file said nothing that reads, it brings the file.
#[test]
fn a_change_brings_a_waiting_file_when_it_alters_what_the_file_says() {
    let before = said("added", "output.v1", "The line.");
    let paths = [kept("changes/waiting.toml")];
    let was = |said: &Said| Base {
        holds: BTreeSet::from(["changes/waiting.toml".to_owned()]),
        said: [("changes/waiting.toml".to_owned(), said.clone())].into(),
        ..Base::default()
    };
    let brings = |now: Said, base: &Base| {
        let tree = [("changes/waiting.toml".to_owned(), now)];
        files(&paths, &tree, base, &[]).brought.len()
    };

    assert_eq!(brings(before.clone(), &was(&before)), 0);
    assert_eq!(
        brings(said("changed", "output.v1", "The line."), &was(&before)),
        1
    );
    assert_eq!(
        brings(
            Said {
                breaks: Some(true),
                ..before.clone()
            },
            &was(&before)
        ),
        1
    );
    assert_eq!(
        brings(said("added", "registry.v1", "The line."), &was(&before)),
        1
    );
    assert_eq!(
        brings(said("added", "output.v1", "Each line."), &was(&before)),
        1
    );
    assert_eq!(brings(before.clone(), &was(&Said::default())), 1);
}

/// A file renamed brings nothing, and the name that it left is removed.
///
/// Scenario: the change removes `changes/waiting.toml`, which the base
/// holds, and adds `changes/waiting-two.toml`, which says what the base's
/// file said; then the same, where the added file says another text.
///
/// Expected behavior:
/// - with the same words, the change brings nothing, and removes
///   `changes/waiting.toml`;
/// - with another text, it brings the added file, and still removes the
///   other.
#[test]
fn a_file_renamed_brings_nothing_and_the_name_that_it_left_is_removed() {
    let before = said("added", "output.v1", "The line.");
    let was = Base {
        holds: BTreeSet::from(["changes/waiting.toml".to_owned()]),
        said: [("changes/waiting.toml".to_owned(), before.clone())].into(),
        ..Base::default()
    };
    let paths = [
        kept("changes/waiting-two.toml"),
        removed("changes/waiting.toml"),
    ];

    let same = [("changes/waiting-two.toml".to_owned(), before.clone())];
    let renamed = files(&paths, &same, &was, &[]);

    assert_eq!(renamed.brought, Vec::new());
    assert_eq!(renamed.removed, ["changes/waiting.toml"]);

    let other = [(
        "changes/waiting-two.toml".to_owned(),
        said("added", "output.v1", "Each line."),
    )];
    let reworded = files(&paths, &other, &was, &[]);

    assert_eq!(
        reworded.brought,
        [("changes/waiting-two.toml", &other[0].1)]
    );
    assert_eq!(reworded.removed, ["changes/waiting.toml"]);
}

/// A change removes a file of `changes/` that it deletes and that the
/// folder no longer holds, and nothing else.
///
/// Scenario: the changed set deletes a file of `changes/` that the folder
/// no longer holds; deletes one that the folder still holds, as a file put
/// back untracked is; deletes a file whose name opens with a dot, a file in
/// a folder under `changes/`, and a file elsewhere; and adds a file that
/// the folder does not hold, as one that is no text is.
///
/// Expected behavior:
/// - the change removes the first file alone.
#[test]
fn a_change_removes_a_file_of_changes_that_it_deletes_and_that_the_folder_no_longer_holds() {
    let tree = [(
        "changes/put-back.toml".to_owned(),
        said("added", "output.v1", "The line."),
    )];
    let paths = [
        removed("changes/.gitkeep"),
        removed("changes/gone.toml"),
        kept("changes/no-text.toml"),
        removed("changes/old/gone.toml"),
        removed("changes/put-back.toml"),
        removed("docs/gone.md"),
    ];

    let done = files(&paths, &tree, &Base::default(), &[]);

    assert_eq!(done.removed, ["changes/gone.toml"]);
}

/// Returns a base that holds `changes/waiting.toml`, which said `said`
/// there.
fn waited(said: &Said) -> Base {
    Base {
        holds: BTreeSet::from(["changes/waiting.toml".to_owned()]),
        said: [("changes/waiting.toml".to_owned(), said.clone())].into(),
        ..Base::default()
    }
}

/// A waiting file of the kind `added` that names only surfaces whose rows
/// the change removes may be removed, and no other file may.
///
/// Scenario: the change deletes `changes/waiting.toml` and removes the row
/// of `output.v1` from the table. The base's file is read five ways: of the
/// kind `added`, naming `output.v1` alone; of the kind `changed`, naming it
/// alone; of the kind `added`, naming it and `registry.v1`, whose row stays;
/// of the kind `added`, naming no surface; and of the kind `added`, naming
/// `output.v1` alone, where the change removes no row.
///
/// Expected behavior:
/// - the first is no removal that the change may not make;
/// - each of the other four is: the file is among those removed.
#[test]
fn a_waiting_file_of_the_kind_added_that_names_only_rows_removed_may_be_removed() {
    let paths = [removed("changes/waiting.toml")];
    let left = ["output.v1".to_owned()];
    let removes =
        |before: Said, left: &[String]| files(&paths, &[], &waited(&before), left).removed.len();

    assert_eq!(removes(said("added", "output.v1", "The line."), &left), 0);
    assert_eq!(removes(said("changed", "output.v1", "The line."), &left), 1);
    assert_eq!(
        removes(
            Said {
                surfaces: vec!["output.v1".to_owned(), "registry.v1".to_owned()],
                ..said("added", "output.v1", "The line.")
            },
            &left
        ),
        1
    );
    assert_eq!(
        removes(
            Said {
                surfaces: Vec::new(),
                ..said("added", "output.v1", "The line.")
            },
            &left
        ),
        1
    );
    assert_eq!(removes(said("added", "output.v1", "The line."), &[]), 1);
}

/// Nothing was released under a surface whose waiting file of the kind
/// `added` the change removes, or rewrites to name it no more.
///
/// Scenario: the change removes the row of `output.v1`, and touches
/// `changes/waiting.toml`, which the base holds. Five ways: the base's file
/// is of the kind `added` and names the surface, and the change deletes it;
/// the same, and the change rewrites it to name `registry.v1` alone; the
/// same, and the change rewrites its text and still names the surface; the
/// base's file is of the kind `changed`, and the change deletes it; and the
/// base's file names `registry.v1` alone, and the change deletes it.
///
/// Expected behavior:
/// - deleted, or rewritten to name the surface no more: `output.v1` is a
///   surface under whose name nothing was released;
/// - still named, of another kind, or never named: no surface is.
#[test]
fn nothing_was_released_under_a_surface_whose_waiting_file_of_the_kind_added_goes() {
    let left = ["output.v1".to_owned()];
    let added = said("added", "output.v1", "The line.");
    let deleted = [removed("changes/waiting.toml")];
    let altered = [kept("changes/waiting.toml")];
    let kept_as = |now: Said| [("changes/waiting.toml".to_owned(), now)];

    assert_eq!(
        files(&deleted, &[], &waited(&added), &left).unreleased,
        ["output.v1"]
    );
    let renamed = kept_as(said("added", "registry.v1", "The registry."));
    assert_eq!(
        files(&altered, &renamed, &waited(&added), &left).unreleased,
        ["output.v1"]
    );
    let reworded = kept_as(said("added", "output.v1", "Each line."));
    assert_eq!(
        files(&altered, &reworded, &waited(&added), &left).unreleased,
        Vec::<&str>::new()
    );
    let changed = said("changed", "output.v1", "The line.");
    assert_eq!(
        files(&deleted, &[], &waited(&changed), &left).unreleased,
        Vec::<&str>::new()
    );
    let other = said("added", "registry.v1", "The registry.");
    assert_eq!(
        files(&deleted, &[], &waited(&other), &left).unreleased,
        Vec::<&str>::new()
    );
}

/// A file of the kind `added` in the folder that still names a surface
/// whose row the change removes is one that waits for it.
///
/// Scenario: the change removes the rows of `output.v1` and `registry.v1`.
/// `changes/` holds a file of the kind `added` that names `output.v1`, and
/// a file of the kind `changed` that names `registry.v1`; the change
/// touches neither.
///
/// Expected behavior:
/// - the file of the kind `added` waits for `output.v1`;
/// - no file waits for `registry.v1`: a file of another kind is none.
#[test]
fn a_file_of_the_kind_added_that_still_names_a_surface_removed_waits_for_it() {
    let left = ["output.v1".to_owned(), "registry.v1".to_owned()];
    let tree = [
        (
            "changes/line.toml".to_owned(),
            said("added", "output.v1", "The line."),
        ),
        (
            "changes/registry.toml".to_owned(),
            said("changed", "registry.v1", "The registry."),
        ),
    ];

    let done = files(&[], &tree, &Base::default(), &left);

    assert_eq!(done.waiting, [("output.v1", "changes/line.toml")]);
}

/// A waiting file whose words are only spaced, cased or ordered otherwise
/// is not brought, and neither is a copy of a file that waits.
///
/// Scenario: `changes/waiting.toml`, which the base holds, names `output.v1`
/// and `registry.v1` and says `The line.`. Three changes: one rewrites its
/// text as ` the  LINE. ` and names the two surfaces in the other order;
/// one leaves it untouched and adds `changes/again.toml`, which says what it
/// says; and one leaves it untouched and adds `changes/more.toml`, which
/// says another text.
///
/// Expected behavior:
/// - the file respaced, recased and reordered is not brought;
/// - the copy of the file that waits is not brought;
/// - the added file that says another text is brought.
#[test]
fn a_waiting_file_respaced_recased_or_reordered_is_not_brought_and_neither_is_a_copy() {
    let before = Said {
        surfaces: vec!["output.v1".to_owned(), "registry.v1".to_owned()],
        ..said("added", "output.v1", "The line.")
    };
    let respaced = [(
        "changes/waiting.toml".to_owned(),
        Said {
            surfaces: vec!["registry.v1".to_owned(), "output.v1".to_owned()],
            ..said("added", "output.v1", " the  LINE. ")
        },
    )];
    let altered = [kept("changes/waiting.toml")];

    assert_eq!(
        files(&altered, &respaced, &waited(&before), &[]).brought,
        Vec::new()
    );

    let copied = [
        ("changes/again.toml".to_owned(), before.clone()),
        ("changes/waiting.toml".to_owned(), before.clone()),
    ];
    let adds_a_copy = [kept("changes/again.toml")];

    assert_eq!(
        files(&adds_a_copy, &copied, &Base::default(), &[]).brought,
        Vec::new()
    );

    let more = [
        (
            "changes/more.toml".to_owned(),
            said("added", "output.v1", "A field."),
        ),
        ("changes/waiting.toml".to_owned(), before),
    ];
    let adds_more = [kept("changes/more.toml")];

    assert_eq!(
        files(&adds_more, &more, &Base::default(), &[]).brought,
        [("changes/more.toml", &more[0].1)]
    );
}
