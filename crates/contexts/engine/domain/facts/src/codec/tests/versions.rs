// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codec's versions: a reader reads its own major alone, reads it
//! first, and ignores what a later minor appends. The bytes after the
//! version are those of [`super::plugin::latin`]'s facts, which hold
//! nothing but their header.

use super::super::encode::refused;
use super::plugin::latin;
use crate::{DecodeError, Facts, VERSION, Version};

/// Returns `version`'s two numbers as varints, then `body`, then `after`.
fn versioned(version: [u8; 2], body: &[u8], after: &[u8]) -> Vec<u8> {
    [&version[..], body, after].concat()
}

/// Returns the bytes of [`latin`]'s facts after their version.
fn body() -> Vec<u8> {
    latin().encode().unwrap().split_off(2)
}

/// A reader refuses a major other than its own before it reads anything after the version.
///
/// Scenario: the facts of a file are given under major 0 and under major 2, just below and just above the reader's, each with minor 0; then the bytes `2.0` alone, then `2.0` and bytes that are no facts of any version.
///
/// Expected behavior:
/// - the version that the crate writes is 1.0;
/// - each of the four is refused as `UnknownMajor` with the version that it states, 0.0 or 2.0, and never as malformed.
#[test]
fn a_reader_refuses_a_major_other_than_its_own_before_it_reads_anything_after_it() {
    let body = body();
    let below = versioned([0x00, 0x00], &body, &[]);
    let above = versioned([0x02, 0x00], &body, &[]);
    let alone = versioned([0x02, 0x00], &[], &[]);
    let junk = versioned([0x02, 0x00], &[0xff; 5], &[]);

    let read = [below, above, alone, junk].map(|bytes| Facts::decode(&bytes));

    let zero = Version { major: 0, minor: 0 };
    let two = Version { major: 2, minor: 0 };
    assert_eq!(VERSION, Version { major: 1, minor: 0 });
    assert_eq!(read[0], Err(DecodeError::UnknownMajor(zero)));
    assert_eq!(read[1], Err(DecodeError::UnknownMajor(two)));
    assert_eq!(read[2], Err(DecodeError::UnknownMajor(two)));
    assert_eq!(read[3], Err(DecodeError::UnknownMajor(two)));
}

/// A reader reads a later minor of its major, and ignores what that minor appends.
///
/// Scenario: the bytes of a file's facts under version 1.1, then under 1.128, whose minor is a varint of two bytes, each with three bytes appended after the facts, and under 1.1 with nothing appended.
///
/// Expected behavior:
/// - each reads as the facts that the bytes hold, the appended bytes ignored.
#[test]
fn a_reader_reads_a_later_minor_and_ignores_what_it_appends() {
    let body = body();
    let one = versioned([0x01, 0x01], &body, &[0x01, 0x02, 0x03]);
    let mut wide = vec![0x01, 0x80, 0x01];
    wide.extend(&body);
    wide.extend([0x01, 0x02, 0x03]);
    let bare = versioned([0x01, 0x01], &body, &[]);

    let read = [one, wide, bare].map(|bytes| Facts::decode(&bytes));

    assert_eq!(read[0], Ok(latin()));
    assert_eq!(read[1], Ok(latin()));
    assert_eq!(read[2], Ok(latin()));
}

/// A reader refuses bytes after the facts of its own minor.
///
/// Scenario: the bytes of a file's facts under version 1.0, as the crate writes them, with one byte appended, then with four.
///
/// Expected behavior:
/// - the first is refused as `Trailing`, minor 0, 1 byte;
/// - the second as `Trailing`, minor 0, 4 bytes.
#[test]
fn a_reader_refuses_bytes_after_the_facts_of_its_own_minor() {
    let body = body();
    let one = versioned([0x01, 0x00], &body, &[0x00]);
    let four = versioned([0x01, 0x00], &body, &[0x00; 4]);

    let read = [one, four].map(|bytes| Facts::decode(&bytes));

    assert_eq!(read[0], Err(DecodeError::Trailing { minor: 0, bytes: 1 }));
    assert_eq!(read[1], Err(DecodeError::Trailing { minor: 0, bytes: 4 }));
}

/// Bytes that state no version are refused as unversioned.
///
/// Scenario: no bytes; a major and no minor; a varint that never ends; a major of six bytes, past the five that a varint of 32 bits holds.
///
/// Expected behavior:
/// - each of the four is refused as `Unversioned`.
#[test]
fn bytes_that_state_no_version_are_refused_as_unversioned() {
    let given: [&[u8]; 4] = [
        &[],
        &[0x01],
        &[0x80, 0x80],
        &[0x81, 0x80, 0x80, 0x80, 0x80, 0x00, 0x00],
    ];

    let read = given.map(Facts::decode);

    assert_eq!(read, [const { Err(DecodeError::Unversioned) }; 4]);
}

/// Bytes after a known version that are no facts are refused as malformed, in the codec's own words.
///
/// Scenario: under version 1.0, the bytes of a file's facts cut before their last byte; then the facts with the byte of their parse status, `NotUtf8`, set to 3, which no status is.
///
/// Expected behavior:
/// - the first is refused as `Malformed`, with postcard's words for bytes that end too soon;
/// - the second as `Malformed`, with postcard's words for a value that serde refuses.
#[test]
fn bytes_after_a_known_version_that_are_no_facts_are_refused_as_malformed() {
    let mut cut = latin().encode().unwrap();
    cut.pop();
    let mut status = latin().encode().unwrap();
    status[35] = 0x03;

    let read = [cut, status].map(|bytes| Facts::decode(&bytes));

    assert_eq!(
        read[0],
        Err(DecodeError::Malformed(
            "Hit the end of buffer, expected more data".to_owned()
        ))
    );
    assert_eq!(
        read[1],
        Err(DecodeError::Malformed(
            "Serde Deserialization Error".to_owned()
        ))
    );
}

/// Each refusal says what happened and what to do, in two sentences.
///
/// Scenario: each of the four ways that bytes are not read as facts is written as text; then the refusal of the writer, made from postcard's error for a sequence whose length it is not told.
///
/// Expected behavior:
/// - each of the reader's texts is exactly the one below, the last sentence of each saying to read the facts from the file's bytes again;
/// - the writer's text is exactly the one below, with postcard's words in it.
#[test]
fn each_refusal_says_what_happened_and_what_to_do() {
    let refusals = [
        DecodeError::Unversioned,
        DecodeError::UnknownMajor(Version { major: 2, minor: 3 }),
        DecodeError::Malformed("Hit the end of buffer, expected more data".to_owned()),
        DecodeError::Trailing { minor: 0, bytes: 4 },
    ];

    let texts = refusals.map(|refusal| refusal.to_string());
    let writer = refused(&postcard::Error::SerializeSeqLengthUnknown).to_string();

    assert_eq!(
        texts,
        [
            "The bytes end before they state the codec's version, so they hold no facts. Read the file's facts from its bytes again.",
            "The facts are written in version 2.3 of the codec, and this reader reads major 1 alone. Read the file's facts from its bytes again.",
            "The bytes after the codec's version are not facts of major 1: Hit the end of buffer, expected more data. Read the file's facts from its bytes again.",
            "The facts are written in version 1.0 of the codec, and 4 bytes follow them that the minor does not write. Read the file's facts from its bytes again.",
        ]
    );
    assert_eq!(
        writer,
        "The codec could not write the facts: The length of a sequence must be known. Keep no facts for the file, and read them from its bytes when they are asked."
    );
}
