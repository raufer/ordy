// SPDX-License-Identifier: MIT OR Apache-2.0
//! The law that facts are pure, through the codec: the same bytes and the
//! same extractor give the same facts and the same encoded bytes, in any
//! order, and what keys them is the content id alone.

use super::plugin::{LATIN, NESTED, OPEN, PLUGIN, latin, nested, open, plugin};
use crate::{ContentId, Extractor, Facts};

/// Returns each file's bytes beside its facts, built by hand.
fn files() -> [(&'static [u8], Facts); 4] {
    [
        (PLUGIN.as_bytes(), plugin()),
        (LATIN, latin()),
        (OPEN.as_bytes(), open()),
        (NESTED.as_bytes(), nested()),
    ]
}

/// Returns, for each of `order`'s indices of [`files`], the content id of the file's bytes and its encoded facts.
fn read_in(order: &[usize]) -> Vec<(usize, ContentId, Vec<u8>)> {
    let files = files();
    order
        .iter()
        .map(|&at| {
            let (bytes, facts) = &files[at];
            (at, ContentId::of(bytes), facts.encode().unwrap())
        })
        .collect()
}

/// Facts are pure: the same bytes give the same content id and the same encoded facts, in any order of reading.
///
/// Scenario: four files and their facts are read in their order, in the reverse order, and interleaved with a second reading of each, every reading taking each file's content id and encoding its facts afresh.
///
/// Expected behavior:
/// - every reading of a file gives the content id and the bytes that its first reading gave;
/// - each content id is the one of its facts' header, and the four ids differ;
/// - the four encodings differ.
#[test]
fn facts_are_pure_the_same_bytes_give_the_same_id_and_bytes_in_any_order() {
    let forward = read_in(&[0, 1, 2, 3]);
    let first: Vec<(ContentId, Vec<u8>)> = forward
        .iter()
        .map(|(_, id, bytes)| (*id, bytes.clone()))
        .collect();

    let backward = read_in(&[3, 2, 1, 0]);
    let interleaved = read_in(&[2, 0, 2, 3, 1, 0, 3, 1]);

    for (at, id, bytes) in backward.iter().chain(&interleaved) {
        assert_eq!((*id, bytes), (first[*at].0, &first[*at].1), "file {at}");
    }
    let files = files();
    for (at, (_, facts)) in files.iter().enumerate() {
        assert_eq!(facts.header.content, first[at].0, "file {at}");
    }
    for (one, two) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
        assert_ne!(first[one].0, first[two].0, "files {one} and {two}");
        assert_ne!(first[one].1, first[two].1, "files {one} and {two}");
    }
}

/// Facts are pure: the extractor's version is part of the facts, and no part of their key.
///
/// Scenario: one file's facts are encoded as extractor 7 read them, and again as extractor 8, with nothing else changed.
///
/// Expected behavior:
/// - the two content ids are one, the id of the file's bytes;
/// - the two encodings differ in one byte alone, the third, which is 7 and then 8;
/// - each reads back with its own extractor.
#[test]
fn facts_are_pure_the_extractor_is_part_of_the_facts_and_no_part_of_their_key() {
    let seventh = plugin();
    let mut eighth = plugin();
    eighth.header.extractor = Extractor::new(8);

    let bytes = [seventh.encode().unwrap(), eighth.encode().unwrap()];

    assert_eq!(seventh.header.content, eighth.header.content);
    assert_eq!(seventh.header.content, ContentId::of(PLUGIN.as_bytes()));
    let differ: Vec<(usize, u8, u8)> = bytes[0]
        .iter()
        .zip(&bytes[1])
        .enumerate()
        .filter(|(_, (one, two))| one != two)
        .map(|(at, (one, two))| (at, *one, *two))
        .collect();
    assert_eq!(bytes[0].len(), bytes[1].len());
    assert_eq!(differ, [(2, 7, 8)]);
    assert_eq!(
        Facts::decode(&bytes[0]).map(|facts| facts.header.extractor),
        Ok(Extractor::new(7))
    );
    assert_eq!(
        Facts::decode(&bytes[1]).map(|facts| facts.header.extractor),
        Ok(Extractor::new(8))
    );
}
