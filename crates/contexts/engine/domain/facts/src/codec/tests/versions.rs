// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codec's versions and its seal: a reader judges the major as soon as
//! it reads it, reads its own major alone, refuses bytes that do not hold
//! their seal, ignores what a later minor appends, and refuses facts that do
//! not hold together, which the writer refuses too. The facts after the
//! seal are those of [`super::plugin::latin`]'s, which hold nothing but
//! their header, each sealed as the codec seals it unless the test damages
//! it.

use std::num::NonZeroU32;

use super::super::encode::refused;
use super::plugin::{at, hex, latin, sealed};
use crate::{
    Cap, Change, DecodeError, Defined, Definition, EncodeError, Extent, Facts, Import, Imported,
    Names, VERSION, Version, seal,
};

/// What the writer and the reader say of facts of a file that is not UTF-8
/// that say anything.
const SAYS_NOTHING: &str = "a file that is not UTF-8 says nothing, and these facts hold a definition, an import, a name list or a cap";

/// Returns the bytes of [`latin`]'s facts after their version and their seal.
fn body() -> Vec<u8> {
    latin().encode().unwrap().split_off(10)
}

/// A reader refuses a major other than its own as soon as it reads it.
///
/// Scenario: the facts of a file are given under major 0 and under major 2, just below and just above the reader's, each with minor 0 and its seal; then `02` alone, which states no minor; then `02` and a minor that never ends; then `2.0` and bytes that are no facts of any version.
///
/// Expected behavior:
/// - the version that the crate writes is 1.0;
/// - each of the five is refused as `UnknownMajor` with the major that it states, 0 or 2, and never as unversioned, corrupt or malformed.
#[test]
fn a_reader_refuses_a_major_other_than_its_own_as_soon_as_it_reads_it() {
    let body = body();
    let below = sealed(&[0x00, 0x00], &body);
    let above = sealed(&[0x02, 0x00], &body);
    let alone = vec![0x02];
    let unending = vec![0x02, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00];
    let junk = [&[0x02, 0x00][..], &[0xff; 5]].concat();

    let read = [below, above, alone, unending, junk].map(|bytes| Facts::decode(&bytes));

    assert_eq!(VERSION, Version { major: 1, minor: 0 });
    assert_eq!(read[0], Err(DecodeError::UnknownMajor { major: 0 }));
    for (at, read) in read.iter().enumerate().skip(1) {
        assert_eq!(read, &Err(DecodeError::UnknownMajor { major: 2 }), "{at}");
    }
}

/// A reader reads a later minor of its major, and ignores what that minor appends.
///
/// Scenario: the bytes of a file's facts under version 1.1, then under 1.128, whose minor is a varint of two bytes, each with three bytes appended after the facts and sealed with them, and under 1.1 with nothing appended.
///
/// Expected behavior:
/// - each reads as the facts that the bytes hold, the appended bytes ignored.
#[test]
fn a_reader_reads_a_later_minor_and_ignores_what_it_appends() {
    let body = body();
    let appended = [&body[..], &[0x01, 0x02, 0x03]].concat();
    let one = sealed(&[0x01, 0x01], &appended);
    let wide = sealed(&[0x01, 0x80, 0x01], &appended);
    let bare = sealed(&[0x01, 0x01], &body);

    let read = [one, wide, bare].map(|bytes| Facts::decode(&bytes));

    assert_eq!(read, [Ok(latin()), Ok(latin()), Ok(latin())]);
}

/// A reader refuses bytes after the facts of its own minor.
///
/// Scenario: the bytes of a file's facts under version 1.0 with one byte appended, then with four, each sealed with what is appended.
///
/// Expected behavior:
/// - the first is refused as `Trailing`, minor 0, 1 byte;
/// - the second as `Trailing`, minor 0, 4 bytes.
#[test]
fn a_reader_refuses_bytes_after_the_facts_of_its_own_minor() {
    let body = body();
    let one = sealed(&[0x01, 0x00], &[&body[..], &[0x00]].concat());
    let four = sealed(&[0x01, 0x00], &[&body[..], &[0x00; 4]].concat());

    let read = [one, four].map(|bytes| Facts::decode(&bytes));

    assert_eq!(read[0], Err(DecodeError::Trailing { minor: 0, bytes: 1 }));
    assert_eq!(read[1], Err(DecodeError::Trailing { minor: 0, bytes: 4 }));
}

/// Bytes that state no version are refused as unversioned.
///
/// Scenario: no bytes; major 1 and no minor; a major that never ends; a major of six bytes, past the five that a varint of 32 bits holds.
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

/// A seal is the first 8 bytes of the SHA-256 of its runs of bytes, one after the other.
///
/// Scenario: the members are the three messages of FIPS 180-2's examples for SHA-256, each given as runs of bytes: no bytes, as no run and as one empty run; `abc`, whole, as `a` and `bc`, and as `ab`, an empty run and `c`; and the message of 56 bytes from `abcdbcde` to `nopq`, whole and cut after its first 8 bytes. Then `bc` and `a`, the runs of `abc` in the other order.
///
/// Expected behavior:
/// - each way of giving a message has the first 8 bytes of the digest that the standard gives the message: `e3b0c44298fc1c14`, `ba7816bf8f01cfea` and `248d6a61d20638b8`;
/// - the runs of `abc` in the other order have another seal.
#[test]
fn a_seal_is_the_first_8_bytes_of_the_sha_256_of_its_runs_one_after_the_other() {
    let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    let given: [(&[&[u8]], &str); 7] = [
        (&[], "e3b0c44298fc1c14"),
        (&[b""], "e3b0c44298fc1c14"),
        (&[b"abc"], "ba7816bf8f01cfea"),
        (&[b"a", b"bc"], "ba7816bf8f01cfea"),
        (&[b"ab", b"", b"c"], "ba7816bf8f01cfea"),
        (&[long], "248d6a61d20638b8"),
        (&[&long[..8], &long[8..]], "248d6a61d20638b8"),
    ];

    let seals = given.map(|(parts, _)| seal(parts).to_vec());
    let reversed = seal(&[b"bc", b"a"]).to_vec();

    for ((_, digest), sealed) in given.iter().zip(&seals) {
        assert_eq!(sealed, &hex(digest), "{digest}");
    }
    assert_ne!(reversed, hex("ba7816bf8f01cfea"));
}

/// Bytes that do not hold their seal are refused as corrupt, wherever they were damaged.
///
/// Scenario: the bytes of a file's facts as the crate writes them, damaged four ways: one byte of the facts changed; one byte of the seal changed; the minor raised from 0 to 1, which the seal covers; and cut inside the seal.
///
/// Expected behavior:
/// - the bytes as written read as the facts;
/// - each of the four damaged is refused as `Corrupt`.
#[test]
fn bytes_that_do_not_hold_their_seal_are_refused_as_corrupt() {
    let written = latin().encode().unwrap();
    let mut fact = written.clone();
    fact[20] ^= 0x01;
    let mut seal = written.clone();
    seal[2] ^= 0x01;
    let mut minor = written.clone();
    minor[1] = 0x01;
    let cut = written[..6].to_vec();

    let read = [fact, seal, minor, cut].map(|bytes| Facts::decode(&bytes));

    assert_eq!(Facts::decode(&written), Ok(latin()));
    assert_eq!(read, [const { Err(DecodeError::Corrupt) }; 4]);
}

/// Sealed bytes after a known version that are no facts are refused as malformed, in the codec's own words.
///
/// Scenario: under version 1.0, the bytes of a file's facts cut before their last byte and sealed again; then the facts with the byte of their parse status, `NotUtf8`, set to 3, which no status is, sealed again.
///
/// Expected behavior:
/// - the first is refused as `Malformed`, with postcard's words for bytes that end too soon;
/// - the second as `Malformed`, with postcard's words for a value that serde refuses.
#[test]
fn sealed_bytes_that_are_no_facts_are_refused_as_malformed() {
    let mut cut = body();
    cut.pop();
    let mut status = body();
    status[33] = 0x03;

    let read = [cut, status].map(|body| Facts::decode(&sealed(&[0x01, 0x00], &body)));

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

/// Returns one statement that sets a list of names to no name, at the top
/// of its file.
fn names() -> Names {
    Names {
        place: at(1, 1),
        guards: Vec::new(),
        change: Change::Sets,
        names: Vec::new(),
        extent: Extent::Whole,
    }
}

/// Returns the facts of a file that is not UTF-8, [`latin`]'s, five times,
/// each given one thing alone that such facts cannot hold: a definition, an
/// import, a statement of `__lazy_modules__`, a statement of `__all__`, and
/// a cap.
fn saying_one_thing_each() -> [Facts; 5] {
    let mut saying = [latin(), latin(), latin(), latin(), latin()];
    saying[0].definitions.push(Definition {
        defined: Defined::Assignment,
        name: "x".to_owned(),
        place: at(1, 1),
        within: Vec::new(),
    });
    saying[1].imports.push(Import {
        imported: Imported::Module {
            module: "json".to_owned(),
            alias: None,
        },
        place: at(1, 1),
        within: Vec::new(),
        lazy: false,
        used_while_loading: None,
    });
    saying[2].lazy_modules.push(names());
    saying[3].all.push(names());
    saying[4].header.caps.push(Cap::Depth {
        bound: 1,
        line: NonZeroU32::MIN,
    });
    saying
}

/// Facts of a file that is not UTF-8 and that say something are refused as incoherent.
///
/// Scenario: the members are the facts of a file that is not UTF-8, each given one thing alone: a definition, an import, a statement of `__lazy_modules__`, a statement of `__all__`, and a cap; each is written in postcard's wire format with no check and sealed, as the crate's own writer writes none of them, and read. The same facts with nothing added are read beside them.
///
/// Expected behavior:
/// - each of the five is refused as `Incoherent`, saying that a file that is not UTF-8 says nothing;
/// - the facts with nothing added are read.
#[test]
fn facts_of_a_file_that_is_not_utf_8_and_say_something_are_refused_as_incoherent() {
    let unchecked = |facts: &Facts| sealed(&[0x01, 0x00], &postcard::to_allocvec(facts).unwrap());
    let saying = saying_one_thing_each().map(|facts| unchecked(&facts));
    let silent = unchecked(&latin());

    let read = saying.map(|bytes| Facts::decode(&bytes));

    for (member, read) in read.iter().enumerate() {
        assert_eq!(
            read,
            &Err(DecodeError::Incoherent(SAYS_NOTHING)),
            "member {member}"
        );
    }
    assert_eq!(Facts::decode(&silent), Ok(latin()));
}

/// The writer refuses facts of a file that is not UTF-8 that say something, as the reader would.
///
/// Scenario: the members are the facts of a file that is not UTF-8, each given one thing alone: a definition, an import, a statement of `__lazy_modules__`, a statement of `__all__`, and a cap; each is encoded. The same facts with nothing added are encoded beside them.
///
/// Expected behavior:
/// - each of the five is refused as `Incoherent`, in the words that the reader's refusal of the same facts carries;
/// - the facts with nothing added are written, and read back.
#[test]
fn the_writer_refuses_facts_of_a_file_that_is_not_utf_8_and_say_something() {
    let saying = saying_one_thing_each();

    let written = saying.map(|facts| facts.encode());
    let silent = latin().encode();

    for (member, written) in written.iter().enumerate() {
        assert_eq!(
            written,
            &Err(EncodeError::Incoherent(SAYS_NOTHING)),
            "member {member}"
        );
    }
    assert_eq!(silent.map(|bytes| Facts::decode(&bytes)), Ok(Ok(latin())));
}

/// Each refusal says what happened and what to do, in two sentences.
///
/// Scenario: each of the six ways that bytes are not read as facts is written as text; then the two refusals of the writer: the one made from postcard's error for a sequence whose length it is not told, and the one for facts that do not hold together.
///
/// Expected behavior:
/// - each of the reader's texts is exactly the one below, the last sentence of each saying to read the facts from the file's bytes again;
/// - each of the writer's texts is exactly the one below, the first with postcard's words in it, the last sentence of each saying to keep no facts for the file.
#[test]
fn each_refusal_says_what_happened_and_what_to_do() {
    let refusals = [
        DecodeError::Unversioned,
        DecodeError::UnknownMajor { major: 2 },
        DecodeError::Corrupt,
        DecodeError::Malformed("Hit the end of buffer, expected more data".to_owned()),
        DecodeError::Trailing { minor: 0, bytes: 4 },
        DecodeError::Incoherent("a file that is not UTF-8 says nothing"),
    ];
    let writers = [
        refused(&postcard::Error::SerializeSeqLengthUnknown),
        EncodeError::Incoherent("a file that is not UTF-8 says nothing"),
    ];

    let texts = refusals.map(|refusal| refusal.to_string());
    let written = writers.map(|refusal| refusal.to_string());

    assert_eq!(
        texts,
        [
            "The bytes end before they state the codec's version, so they hold no facts. Read the file's facts from its bytes again.",
            "The facts are written in major 2 of the codec, and this reader reads major 1 alone. Read the file's facts from its bytes again.",
            "The bytes do not hold their seal, so they were damaged. Read the file's facts from its bytes again.",
            "The bytes after the seal are not facts of major 1: Hit the end of buffer, expected more data. Read the file's facts from its bytes again.",
            "The facts are written in version 1.0 of the codec, and 4 bytes follow them that the minor does not write. Read the file's facts from its bytes again.",
            "The facts do not hold together: a file that is not UTF-8 says nothing. Read the file's facts from its bytes again.",
        ]
    );
    assert_eq!(
        written,
        [
            "The codec could not write the facts: The length of a sequence must be known. Keep no facts for the file, and read them from its bytes when they are asked.",
            "The facts do not hold together: a file that is not UTF-8 says nothing. Keep no facts for the file, and read them from its bytes when they are asked.",
        ]
    );
}
