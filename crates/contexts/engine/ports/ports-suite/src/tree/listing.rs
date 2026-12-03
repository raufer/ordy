// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of what a tree lists and gives: its entries, the bytes of
//! its files, to one thread and to several at once, and their tokens. Each
//! panics where the tree fails it, and its doc lists what it checks, which
//! a test that calls it lists as its outcomes.

use std::sync::Barrier;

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

/// How many threads ask a tree for its files' bytes at once.
const THREADS: usize = 4;

/// What one thread was given: each path that it asked for, in the order
/// asked, with the bytes or the refusal that the tree gave.
type Given = Vec<(TreePath, Result<Vec<u8>, TreeError>)>;

/// Asserts that `tree`, which holds what `prepared` says, gives its files'
/// bytes to several threads at once. It checks that:
///
/// - the prepared tree holds two files or more, so that the threads ask
///   in orders of their own;
/// - each of four threads, which start together and each ask once for
///   every file, from a file of its own on in the order of the paths and
///   round to the first, is given an answer for every file, and stops at
///   none;
/// - and each answer is the file's prepared bytes.
///
/// # Panics
///
/// Where the tree fails one of these.
pub fn assert_gives_bytes_to_threads<T: Tree + Sync>(tree: &T, prepared: &Prepared) {
    let files = files(prepared);
    assert!(files.len() > 1, "the prepared tree holds two files or more");
    let start = Barrier::new(THREADS);
    let given: Vec<Given> = std::thread::scope(|scope| {
        let asking: Vec<_> = (0..THREADS)
            .map(|first| {
                let (files, start) = (&files, &start);
                scope.spawn(move || {
                    start.wait();
                    let order = files.iter().cycle().skip(first).take(files.len());
                    let asked = order.map(|(place, _)| (place.clone(), tree.bytes(place)));
                    asked.collect::<Given>()
                })
            })
            .collect();
        asking
            .into_iter()
            .map(|thread| thread.join().unwrap_or_default())
            .collect()
    });
    for asked in &given {
        assert_eq!(
            asked.len(),
            files.len(),
            "each thread is given an answer for every file"
        );
        for (place, bytes) in asked {
            let prepared = files.iter().find(|(file, _)| file == place);
            assert_eq!(
                bytes.as_ref().ok(),
                prepared.map(|(_, content)| *content),
                "the bytes of {place:?}, asked from several threads at once"
            );
        }
    }
}
