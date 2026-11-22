// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codec's fuzz target, seeded: facts of every shape read back as
//! written, and no bytes make the reader panic. The seeds are fixed, so a
//! failure repeats, and `cargo xtask verify` runs it as it runs every test.
//! Each test also counts what it drew, so that a generator that stops
//! drawing a shape, or a mutation that never reaches the facts, is red.

use super::census::census;
use super::random::Random;
use crate::{DecodeError, Facts};

/// How many facts the round trip draws.
const FACTS: u64 = 2_000;

/// How many byte strings, and as many mutated encodings, the reader is given.
const BYTES: u64 = 20_000;

/// Every word that the census gives the drawn facts: each alternative of
/// each sum, each list holding an item, each width of UTF-8, the empty and
/// the long text, and each number of [`super::random::NUMBERS`] and
/// [`super::random::OFFSETS`], in the order of their bytes.
const DRAWN: [&str; 72] = [
    "a character of width 1",
    "a character of width 2",
    "a character of width 3",
    "a character of width 4",
    "a relative origin with a module",
    "a relative origin with no module",
    "a text of more than 127 bytes",
    "a text with no character",
    "an alias",
    "body Class",
    "body Function",
    "body Method",
    "cap Depth",
    "change Deletes",
    "change Extends",
    "change Removes",
    "change Sets",
    "clause Else with a finally",
    "clause Else with no finally",
    "clause Except with a finally",
    "clause Except with no finally",
    "clause Finally",
    "clause Try with a finally",
    "clause Try with no finally",
    "defined Assignment",
    "defined Class",
    "defined Function",
    "extent Partial",
    "extent Whole",
    "guard For",
    "guard If",
    "guard Match",
    "guard Try",
    "guard TypeChecking",
    "guard While",
    "guard With",
    "imported Module",
    "imported Name",
    "imported Star",
    "lazy",
    "no alias",
    "not lazy",
    "not used while loading",
    "number 0",
    "number 1",
    "number 127",
    "number 128",
    "number 16383",
    "number 16384",
    "number 4294967295",
    "offset 0",
    "offset 1",
    "offset 127",
    "offset 128",
    "offset 18446744073709551615",
    "origin Absolute",
    "origin Relative",
    "parse Invalid",
    "parse NotUtf8",
    "parse Valid",
    "some caps",
    "some definitions",
    "some guards of a name list",
    "some imports",
    "some lazy modules",
    "some names of a name list",
    "some places refused",
    "some public names",
    "some within",
    "used while loading",
    "within Body",
    "within Guard",
];

/// Returns what the reader makes of the bytes of `read`'s facts, encoded
/// again; none where `read` is a refusal.
fn again(read: &Result<Facts, DecodeError>) -> Option<Result<Facts, DecodeError>> {
    let facts = read.as_ref().ok()?;
    Some(Facts::decode(&facts.encode().unwrap()))
}

/// Returns whether `read` got past the version to the facts.
const fn reached(read: &Result<Facts, DecodeError>) -> bool {
    !matches!(
        read,
        Err(DecodeError::Unversioned | DecodeError::UnknownMajor(_))
    )
}

/// Facts are pure: every drawn facts encodes to one set of bytes, reads back as written, and is refused when cut short.
///
/// Scenario: 2,000 facts are drawn from seeds 0 to 1,999, each holding up to three of every list, of every alternative of every sum, with texts of each UTF-8 width and numbers at each end of a varint's widths; each is encoded twice and read back, and each proper prefix of the first 100 encodings is read.
///
/// Expected behavior:
/// - the census of what was drawn is exactly `DRAWN`: every alternative of every sum, each list holding an item, a lazy import, a name used while loading, each width of UTF-8 and each number;
/// - each facts' two encodings are one;
/// - each encoding reads back as the facts that wrote it;
/// - each proper prefix of the first 100 is refused.
#[test]
fn facts_are_pure_every_drawn_facts_reads_back_as_written_and_is_refused_cut_short() {
    let drawn: Vec<Facts> = (0..FACTS).map(|seed| Random::new(seed).facts()).collect();

    let encoded: Vec<(Vec<u8>, Vec<u8>)> = drawn
        .iter()
        .map(|facts| (facts.encode().unwrap(), facts.encode().unwrap()))
        .collect();

    assert_eq!(census(&drawn), DRAWN);
    for (facts, (once, twice)) in drawn.iter().zip(&encoded) {
        assert_eq!(once, twice, "{facts:?}");
        assert_eq!(Facts::decode(once).as_ref(), Ok(facts), "{facts:?}");
    }
    for (once, _) in encoded.iter().take(100) {
        for end in 0..once.len() {
            assert!(
                Facts::decode(&once[..end]).is_err(),
                "{once:?} cut at {end}"
            );
        }
    }
}

/// Facts are pure: no bytes make the reader panic, and what it reads reads back the same.
///
/// Scenario: the reader is given 20,000 byte strings of up to 47 bytes drawn from a seed, about half of them opening with major 1 and a minor of 0 or 1 so that they reach the facts; then 20,000 encodings of drawn facts, each with one byte set to a drawn value, one byte inserted, or a drawn byte appended.
///
/// Expected behavior:
/// - the reader returns for every input, and every facts that it reads is read back the same once encoded again;
/// - of the byte strings, some are refused before the facts, as `Unversioned` or `UnknownMajor`, some after the version, as `Malformed`, and a third or more reach the facts;
/// - each of the three mutations is made, nine in ten mutated encodings or more reach the facts, and some read as facts and some are refused.
#[test]
fn facts_are_pure_no_bytes_make_the_reader_panic() {
    let mut random = Random::new(u64::MAX);
    let (mut read_as_facts, mut read_back) = (0_u64, 0_u64);
    let (mut before, mut malformed, mut strings_reached) = (0_u64, 0_u64, 0_u64);
    let (mut kinds, mut mutated_reached, mut mutated) = ([0_u64; 3], 0_u64, (0_u64, 0_u64));

    for _ in 0..BYTES {
        let length = random.below(48);
        let mut bytes: Vec<u8> = (0..length).map(|_| random.byte()).collect();
        if random.below(2) == 0 && bytes.len() >= 2 {
            bytes[0] = 1;
            bytes[1] = u8::try_from(random.below(2)).unwrap();
        }
        let read = Facts::decode(&bytes);
        if let Some(again) = again(&read) {
            assert_eq!(again, read, "{bytes:?}");
            read_back += 1;
        }
        read_as_facts += u64::from(read.is_ok());
        strings_reached += u64::from(reached(&read));
        match read {
            Err(DecodeError::Unversioned | DecodeError::UnknownMajor(_)) => before += 1,
            Err(DecodeError::Malformed(_)) => malformed += 1,
            Ok(_) | Err(DecodeError::Trailing { .. }) => {}
        }
    }
    for seed in 0..BYTES {
        let mut bytes = Random::new(seed).facts().encode().unwrap();
        let at = random.below(bytes.len());
        let value = random.byte();
        let kind = random.below(3);
        match kind {
            0 => bytes[at] = value,
            1 => bytes.insert(at, value),
            _ => bytes.push(value),
        }
        kinds[kind] += 1;
        let read = Facts::decode(&bytes);
        if let Some(again) = again(&read) {
            assert_eq!(again, read, "{bytes:?}");
            read_back += 1;
        }
        read_as_facts += u64::from(read.is_ok());
        mutated_reached += u64::from(reached(&read));
        match read {
            Ok(_) => mutated.0 += 1,
            Err(_) => mutated.1 += 1,
        }
    }

    assert_eq!(read_back, read_as_facts);
    assert!(read_back > 0);
    assert!(before > 0 && malformed > 0, "{before} {malformed}");
    assert!(strings_reached * 3 >= BYTES, "{strings_reached}");
    assert!(kinds.iter().all(|made| *made > 0), "{kinds:?}");
    assert!(mutated_reached * 10 >= BYTES * 9, "{mutated_reached}");
    assert!(mutated.0 > 0 && mutated.1 > 0, "{mutated:?}");
}
