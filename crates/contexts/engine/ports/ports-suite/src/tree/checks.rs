// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks that every adapter of a tree passes. Each panics where the
//! adapter fails it, and its doc lists what it checks, which a test that
//! calls it lists as its outcomes.

use std::collections::BTreeMap;

use ports::{Changes, Entry, Kind, Revisions, Token, Tree, TreeError, TreePath};

use super::prepared::{Prepared, Stands};

/// Returns the path that `bytes` spell, which a prepared tree's are.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
fn path(bytes: &[u8]) -> TreePath {
    match TreePath::new(bytes) {
        Ok(path) => path,
        Err(error) => panic!("a prepared path names a place inside a tree: {error}"),
    }
}

/// Returns the files of `tree` with the token of each, asked together.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
fn tokens<T: Tree>(tree: &T) -> BTreeMap<TreePath, Token> {
    let files: Vec<TreePath> = listed(tree)
        .into_iter()
        .filter(|entry| entry.kind == Kind::File)
        .map(|entry| entry.path)
        .collect();
    let tokens = match tree.tokens(&files) {
        Ok(tokens) => tokens,
        Err(error) => panic!("the tree gives the token of each file that it lists: {error}"),
    };
    assert_eq!(tokens.len(), files.len(), "one token for each path asked");
    files.into_iter().zip(tokens).collect()
}

/// Returns the entries of `tree`.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
fn listed<T: Tree>(tree: &T) -> Vec<Entry> {
    match tree.entries() {
        Ok(entries) => entries,
        Err(error) => panic!("the tree lists its entries: {error}"),
    }
}

/// Asserts that `tree` holds exactly what `prepared` says. It checks that:
///
/// - the entries stand in the order of their paths, each path once;
/// - the entries are exactly the prepared paths, each of its prepared kind,
///   a link with its prepared target;
/// - the bytes of each file are the prepared bytes;
/// - the tokens, asked together, are one for each file, and two files
///   carry equal tokens exactly where their bytes are equal.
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
        .stands()
        .map(|(bytes, stands)| Entry {
            path: path(bytes),
            kind: match stands {
                Stands::File(_) => Kind::File,
                Stands::Link(target) => Kind::Link(target.clone()),
                Stands::Nested => Kind::Nested,
            },
        })
        .collect();
    assert_eq!(entries, expected, "the entries are the prepared ones");
    let tokens = tokens(tree);
    let files: Vec<(TreePath, &Vec<u8>)> = prepared
        .stands()
        .filter_map(|(bytes, stands)| match stands {
            Stands::File(content) => Some((path(bytes), content)),
            Stands::Link(_) | Stands::Nested => None,
        })
        .collect();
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

/// Asserts that `tree`, which holds what `prepared` says, refuses what is
/// no file of it. It checks that:
///
/// - the bytes and the token of `no/such/file.py`, which no prepared tree
///   holds, are refused as no such file;
/// - the bytes and the token of each folder that stands above a prepared
///   path are refused as no such file;
/// - the bytes and the token of each link and each nested tree are refused
///   as not a file.
///
/// # Panics
///
/// Where the tree fails one of these.
pub fn assert_refuses<T: Tree>(tree: &T, prepared: &Prepared) {
    let absent = path(b"no/such/file.py");
    let mut folders = vec![absent];
    for (bytes, _) in prepared.stands() {
        let mut parts: Vec<&[u8]> = bytes.split(|byte| *byte == b'/').collect();
        while parts.len() > 1 {
            parts.pop();
            folders.push(path(&parts.join(&b'/')));
        }
    }
    for place in folders {
        let refusal = Err(TreeError::NoSuchFile {
            path: place.clone(),
        });
        assert_eq!(tree.bytes(&place), refusal, "the bytes of {place:?}");
        let refusal = Err(TreeError::NoSuchFile {
            path: place.clone(),
        });
        assert_eq!(
            tree.tokens(std::slice::from_ref(&place)),
            refusal,
            "the token of {place:?}"
        );
    }
    for (bytes, stands) in prepared.stands() {
        if matches!(stands, Stands::Link(_) | Stands::Nested) {
            let place = path(bytes);
            let refusal = Err(TreeError::NotAFile {
                path: place.clone(),
            });
            assert_eq!(tree.bytes(&place), refusal, "the bytes of {place:?}");
            let refusal = Err(TreeError::NotAFile {
                path: place.clone(),
            });
            assert_eq!(
                tree.tokens(std::slice::from_ref(&place)),
                refusal,
                "the token of {place:?}"
            );
        }
    }
}

/// Asserts that `head` tells what changed since `base` as `expected`
/// says. It checks that:
///
/// - what changed from `base` to `head` is exactly `expected`;
/// - with no move, it is what the plain comparison of the two trees gives
///   with no move;
/// - nothing changed from `head` to `head`.
///
/// # Panics
///
/// Where the trees fail one of these.
pub fn assert_tells<T: Tree>(base: &T, head: &T, expected: &Changes) {
    let told = head.changed_since(base);
    assert_eq!(
        told.as_ref(),
        Ok(expected),
        "what changed from the base to the head"
    );
    let plain = Changes::between(base, head).map(Changes::with_no_move);
    assert_eq!(
        told.map(Changes::with_no_move),
        plain,
        "with no move, what the plain comparison gives"
    );
    assert_eq!(
        head.changed_since(head),
        Ok(Changes::default()),
        "nothing changed from the head to itself"
    );
}

/// Asserts that the tokens of two trees of one adapter follow the bytes.
/// It checks that:
///
/// - of the paths that both trees hold as files, some carry the same bytes
///   in both and some other bytes, so that both cases are met;
/// - each such path carries the same token in both trees exactly where its
///   bytes are the same in both.
///
/// # Panics
///
/// Where the trees fail one of these.
pub fn assert_follows_bytes<T: Tree>(base: &T, head: &T) {
    let before = tokens(base);
    let after = tokens(head);
    let mut same = 0;
    let mut other = 0;
    for (place, token) in &before {
        let Some(later) = after.get(place) else {
            continue;
        };
        let bytes_are_equal = base.bytes(place) == head.bytes(place);
        if bytes_are_equal {
            same += 1;
        } else {
            other += 1;
        }
        assert_eq!(
            token == later,
            bytes_are_equal,
            "the tokens of {place:?} are equal exactly where its bytes are"
        );
    }
    assert!(
        same > 0 && other > 0,
        "{same} files kept their bytes and {other} did not"
    );
}

/// Asserts that `revisions` holds no revision named `name`. It checks that:
///
/// - asking for the tree at `name` is refused as no such revision, with
///   the name that was asked.
///
/// # Panics
///
/// Where a tree is given, or the refusal is another.
pub fn assert_knows_no<R: Revisions>(revisions: &R, name: &str) {
    let refusal = revisions.tree(name).map(|tree| tree.revision());
    let expected = Err(TreeError::NoSuchRevision {
        revision: name.to_owned(),
    });
    assert_eq!(refusal, expected, "the tree at {name}");
}
