// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of what a tree refuses: what is no file of it, whatever a
//! disk beneath an adapter would give there.

use std::collections::BTreeSet;

use ports::{Tree, TreeError, TreePath};

use super::asked::path;
use super::prepared::{Placed, Prepared, reached};

/// The bytes of `é` as one composed letter, as a prepared path spells it.
const COMPOSED: &[u8] = "\u{e9}".as_bytes();

/// The bytes of `é` as `e` and a combining accent, another spelling of the
/// same letter.
const DECOMPOSED: &[u8] = "e\u{301}".as_bytes();

/// Returns `spelled` with the case of each ASCII letter changed, and
/// nothing where it holds no such letter.
fn in_the_other_case(spelled: &[u8]) -> Option<Vec<u8>> {
    let changed: Vec<u8> = spelled
        .iter()
        .map(|byte| {
            if byte.is_ascii_lowercase() {
                byte.to_ascii_uppercase()
            } else {
                byte.to_ascii_lowercase()
            }
        })
        .collect();
    (changed != spelled).then_some(changed)
}

/// Returns `spelled` with each composed `é` decomposed, and nothing where
/// it holds none.
fn decomposed(spelled: &[u8]) -> Option<Vec<u8>> {
    let mut changed = Vec::new();
    let mut rest = spelled;
    while let Some(at) = rest
        .windows(COMPOSED.len())
        .position(|window| window == COMPOSED)
    {
        changed.extend_from_slice(rest.get(..at)?);
        changed.extend_from_slice(DECOMPOSED);
        rest = rest.get(at + COMPOSED.len()..)?;
    }
    changed.extend_from_slice(rest);
    (changed != spelled).then_some(changed)
}

/// Returns each path at which a tree that holds what `prepared` says holds
/// no file, in the order in which [`assert_refuses`] lists them.
fn absent(prepared: &Prepared) -> Vec<TreePath> {
    let held: BTreeSet<&[u8]> = prepared.placed().map(|(spelled, _)| spelled).collect();
    let mut absent = vec![path(b"no/such/file.py")];
    let mut folders = BTreeSet::new();
    for spelled in &held {
        let mut parts: Vec<&[u8]> = spelled.split(|byte| *byte == b'/').collect();
        while parts.len() > 1 {
            parts.pop();
            folders.insert(parts.join(&b'/'));
        }
    }
    absent.extend(folders.iter().map(|folder| path(folder)));
    for (link, placed) in prepared.placed() {
        let Placed::Link(target) = placed else {
            continue;
        };
        let Some(mut folder) = reached(link, target) else {
            continue;
        };
        folder.push(b'/');
        for rest in held.iter().filter_map(|other| other.strip_prefix(&*folder)) {
            absent.push(path(&[link, b"/", rest].concat()));
        }
    }
    absent.extend(
        held.iter()
            .map(|spelled| path(&[spelled, b"/inside.py".as_slice()].concat())),
    );
    let respelled = held
        .iter()
        .filter_map(|spelled| in_the_other_case(spelled))
        .chain(held.iter().filter_map(|spelled| decomposed(spelled)));
    absent.extend(
        respelled
            .filter(|spelled| !held.contains(spelled.as_slice()))
            .map(|spelled| path(&spelled)),
    );
    for (spelled, placed) in prepared.placed() {
        if !matches!(placed, Placed::File(_)) {
            continue;
        }
        let backslashed: Vec<u8> = spelled
            .iter()
            .map(|byte| if *byte == b'/' { b'\\' } else { *byte })
            .collect();
        let read_otherwise = [
            [spelled, b".".as_slice()].concat(),
            [spelled, b" ".as_slice()].concat(),
            [spelled, b"::$DATA".as_slice()].concat(),
            [b"x\\..\\".as_slice(), backslashed.as_slice()].concat(),
            backslashed,
        ];
        absent.extend(
            read_otherwise
                .iter()
                .filter(|other| !held.contains(other.as_slice()))
                .map(|other| path(other)),
        );
    }
    absent
}

/// Asserts that `tree` refuses `place` as `refusal` says, however it is
/// asked: its bytes; its token, asked alone; and, where the tree has
/// files, `files`, its token asked in one request after the first file,
/// before it, in the middle of every file, and after every file.
fn assert_refused<T: Tree>(tree: &T, files: &[TreePath], place: &TreePath, refusal: &TreeError) {
    assert_eq!(
        tree.bytes(place).as_ref(),
        Err(refusal),
        "the bytes of {place:?}"
    );
    assert_eq!(
        tree.tokens(std::slice::from_ref(place)).as_ref(),
        Err(refusal),
        "the token of {place:?}, asked alone"
    );
    let Some(file) = files.first() else {
        return;
    };
    let mut among = files.to_vec();
    among.insert(files.len() / 2, place.clone());
    let mut after = files.to_vec();
    after.push(place.clone());
    let requests = [
        (vec![file.clone(), place.clone()], "after a file"),
        (vec![place.clone(), file.clone()], "before a file"),
        (among, "among every file"),
        (after, "after every file"),
    ];
    for (request, shape) in requests {
        assert_eq!(
            tree.tokens(&request).as_ref(),
            Err(refusal),
            "the token of {place:?}, asked {shape}"
        );
    }
}

/// Asserts that `tree`, which holds what `prepared` says, refuses what is
/// no file of it. It checks that the bytes of each of these, its token
/// asked alone, and its token asked in one request after the first
/// prepared file, before it, in the middle of every prepared file and
/// after every prepared file, are refused as no such file:
///
/// - `no/such/file.py`, which no prepared tree holds;
/// - each folder that stands above a prepared path;
/// - each path that a disk would reach through a prepared link to a
///   folder of the tree: the link's path, and what stands beneath that
///   folder;
/// - `inside.py` beneath each prepared file, link and nested tree;
/// - each prepared path with the case of each of its ASCII letters
///   changed, and each with its composed `é` (U+00E9) written as `e` and
///   U+0301, where the tree holds no such spelling: these two spellings,
///   and no other letter's and no other form's;
/// - each prepared file's path as a system that reads names otherwise
///   than by their bytes would take it: with `\` between its parts, where
///   it has parts; after `x\..\`; with a `.` or a space after it; and
///   with `::$DATA` after it;
///
/// and that, asked in the same six ways, each of these is refused as not
/// a file:
///
/// - each prepared link, and each prepared nested tree.
///
/// # Panics
///
/// Where the tree fails one of these.
pub fn assert_refuses<T: Tree>(tree: &T, prepared: &Prepared) {
    let files: Vec<TreePath> = prepared
        .placed()
        .filter(|(_, placed)| matches!(placed, Placed::File(_)))
        .map(|(spelled, _)| path(spelled))
        .collect();
    for place in absent(prepared) {
        let refusal = TreeError::NoSuchFile {
            path: place.clone(),
        };
        assert_refused(tree, &files, &place, &refusal);
    }
    for (spelled, placed) in prepared.placed() {
        if matches!(placed, Placed::Link(_) | Placed::Nested) {
            let place = path(spelled);
            let refusal = TreeError::NotAFile {
                path: place.clone(),
            };
            assert_refused(tree, &files, &place, &refusal);
        }
    }
}
