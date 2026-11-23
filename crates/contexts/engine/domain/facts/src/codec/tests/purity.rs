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

/// Returns the facts of [`PLUGIN`] as extractor `number` read them, and their bytes.
fn read_by(number: u32) -> (Facts, Vec<u8>) {
    let mut facts = plugin();
    facts.header.extractor = Extractor::new(number);
    let bytes = facts.encode().unwrap();
    (facts, bytes)
}

/// Facts are pure: the extractor's version is part of the facts, and no part of their key.
///
/// Scenario: one file's facts are encoded as extractors 7 and 8 read them, whose numbers are varints of one byte, and as extractors 127 and 128, whose numbers are varints of one byte and of two, with nothing else changed.
///
/// Expected behavior:
/// - every content id is one, the id of the file's bytes;
/// - the bytes of 7 and of 8 are as long, and differ in the seal and in the extractor's own byte alone, 7 and then 8;
/// - the bytes of 128 are one byte longer than those of 127, and with the seal and the extractor's own bytes left out, `7f` and `80 01`, the rest is one;
/// - each reads back with its own extractor.
#[test]
fn facts_are_pure_the_extractor_is_part_of_the_facts_and_no_part_of_their_key() {
    let (seventh, eighth) = (read_by(7), read_by(8));
    let (narrow, wide) = (read_by(127), read_by(128));

    let differ: Vec<usize> = seventh
        .1
        .iter()
        .zip(&eighth.1)
        .enumerate()
        .filter(|(_, (one, two))| one != two)
        .map(|(at, _)| at)
        .collect();

    let file = ContentId::of(PLUGIN.as_bytes());
    for (facts, _) in [&seventh, &eighth, &narrow, &wide] {
        assert_eq!(facts.header.content, file);
    }
    assert_eq!(seventh.1.len(), eighth.1.len());
    assert!(differ.iter().all(|at| (2..11).contains(at)), "{differ:?}");
    assert_eq!((seventh.1[10], eighth.1[10]), (7, 8));
    assert_eq!(wide.1.len(), narrow.1.len() + 1);
    assert_eq!(
        (&narrow.1[10..11], &wide.1[10..12]),
        (&[0x7f][..], &[0x80, 0x01][..])
    );
    assert_eq!(
        (&narrow.1[..2], &narrow.1[11..]),
        (&wide.1[..2], &wide.1[12..])
    );
    for (facts, bytes) in [seventh, eighth, narrow, wide] {
        let read = Facts::decode(&bytes).map(|read| read.header.extractor);
        assert_eq!(read, Ok(facts.header.extractor));
    }
}
