// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of what a tree lists and gives: its entries, the bytes of
//! its files, and their tokens. Each panics where the tree fails it, and
//! its doc lists what it checks, which a test that calls it lists as its
//! outcomes.

use ports::{Entry, Stands, Token, Tree, TreeError, TreePath};

use super::asked::{listed, path, tokens, tokens_of};
use super::prepared::{Placed, Prepared};

/// Returns the paths of the files of `prepared`, with the bytes of each.
fn files(prepared: &Prepared) -> Vec<(TreePath, &Vec<u8>)> {
    prepared
        .placed()
        .filter_map(|(bytes, placed)| match placed {
            Placed::File(content) => Some((path(bytes), content)),
            Placed::Link(_) | Placed::Nested => None,
        })
        .collect()
}

/// Asserts that `tree` holds exactly what `prepared` says. It checks that:
///
/// - the entries stand in the order of their paths, byte by byte, each
///   path once;
/// - the entries are exactly the prepared paths, a file, a link with its
///   prepared target or a nested tree as each was placed;
/// - the bytes of each file are the prepared bytes;
/// - the tokens, asked together, are one for each file;
/// - two files carry equal tokens exactly where their bytes are equal.
///
/// # Panics
///
/// Where the tree fails one of these.
pub fn assert_holds<T: Tree>(tree: &T, prepared: &Prepared) {
    let entries = listed(tree);
    assert!(
        entries
            .windows(2)
            .all(|pair| matches!(pair, [one, other] if one.path < other.path)),
        "the entries stand in the order of their paths, each path once: {entries:?}"
    );
    let expected: Vec<Entry> = prepared
        .placed()
        .map(|(bytes, placed)| Entry {
            path: path(bytes),
            stands: match placed {
                Placed::File(_) => Stands::File,
                Placed::Link(target) => Stands::Link(target.clone()),
                Placed::Nested => Stands::Nested,
            },
        })
        .collect();
    assert_eq!(entries, expected, "the entries are the prepared ones");
    let tokens = tokens(tree);
    let files = files(prepared);
    for (place, content) in &files {
        assert_eq!(
            tree.bytes(place).as_ref(),
            Ok(*content),
            "the bytes of {place:?}"
        );
    }
    for (one, bytes_of_one) in &files {
        for (other, bytes_of_other) in &files {
            assert_eq!(
                tokens.get(one) == tokens.get(other),
                bytes_of_one == bytes_of_other,
                "the tokens of {one:?} and {other:?} are equal exactly where their bytes are"
            );
        }
    }
}

/// Asserts that `tree`, which holds what `prepared` says, gives its tokens
/// as they are asked. It checks that:
///
/// - the prepared tree holds two files or more, so that an order is asked;
/// - asked for its files last path first, and then for its first file once
///   more, the tree gives one token for each path asked, the path asked
///   twice answered twice;
/// - those tokens stand in the order asked: each is the token that the
///   tree gives for its path asked alone;
/// - asked for a file and then for `no/such/file.py` and
///   `no/other/file.py`, neither of which a prepared tree holds, the tree
///   refuses the first of the two as no such file;
/// - where the prepared tree holds a link or a nested tree: asked for the
///   first of them and then for `no/such/file.py`, the tree refuses the
///   first as not a file, since it is the first path asked that is no
///   file, whatever the tree looks for first; and asked for it and then
///   for the first prepared file, the tree refuses it as not a file too.
///
/// # Panics
///
/// Where the tree fails one of these.
pub fn assert_tokens_as_asked<T: Tree>(tree: &T, prepared: &Prepared) {
    let files: Vec<TreePath> = files(prepared)
        .into_iter()
        .map(|(place, _)| place)
        .collect();
    assert!(files.len() > 1, "the prepared tree holds two files or more");
    let mut asked: Vec<TreePath> = files.iter().rev().cloned().collect();
    asked.extend(files.first().cloned());
    let alone: Vec<Token> = asked
        .iter()
        .flat_map(|place| tokens_of(tree, std::slice::from_ref(place)))
        .collect();
    let together = tokens_of(tree, &asked);
    assert_eq!(
        together.len(),
        asked.len(),
        "one token for each path asked, a path asked twice answered twice"
    );
    assert_eq!(together, alone, "the tokens stand in the order asked");
    let absent = path(b"no/such/file.py");
    let asked: Vec<TreePath> = files
        .first()
        .cloned()
        .into_iter()
        .chain([absent.clone(), path(b"no/other/file.py")])
        .collect();
    assert_eq!(
        tree.tokens(&asked),
        Err(TreeError::NoSuchFile { path: absent }),
        "the refusal is for the first path asked that is no file"
    );
    let unfollowed = prepared
        .placed()
        .find_map(|(spelled, placed)| match placed {
            Placed::Link(_) | Placed::Nested => Some(path(spelled)),
            Placed::File(_) => None,
        });
    if let Some(unfollowed) = unfollowed {
        let asked = [unfollowed.clone(), path(b"no/such/file.py")];
        assert_eq!(
            tree.tokens(&asked),
            Err(TreeError::NotAFile {
                path: unfollowed.clone()
            }),
            "the refusal is for what is no file, asked before a path that is not there"
        );
        let asked: Vec<TreePath> = [unfollowed.clone()]
            .into_iter()
            .chain(files.first().cloned())
            .collect();
        assert_eq!(
            tree.tokens(&asked),
            Err(TreeError::NotAFile { path: unfollowed }),
            "the refusal is for what is no file, asked before a file"
        );
    }
}
