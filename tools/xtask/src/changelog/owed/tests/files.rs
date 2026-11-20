// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files of `changes/` a change brings, and which it removes.

use std::collections::BTreeSet;

use super::{kept, removed, said};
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

    let done = files(&paths, &tree, &Base::default());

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
        files(&paths, &tree, base).brought.len()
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
    let renamed = files(&paths, &same, &was);

    assert_eq!(renamed.brought, Vec::new());
    assert_eq!(renamed.removed, ["changes/waiting.toml"]);

    let other = [(
        "changes/waiting-two.toml".to_owned(),
        said("added", "output.v1", "Each line."),
    )];
    let reworded = files(&paths, &other, &was);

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

    let done = files(&paths, &tree, &Base::default());

    assert_eq!(done.removed, ["changes/gone.toml"]);
}
