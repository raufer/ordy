// SPDX-License-Identifier: MIT OR Apache-2.0
//! The writing and the reading back of numbers, runs and flags.

use crate::{Cursor, Writer};

/// Each number is written little-endian, in its own width, and read back as it was.
///
/// Scenario: a writer writes the number 7 in four bytes, 258 in eight and -2 in sixteen; a cursor reads them back.
///
/// Expected behavior:
/// - the bytes are 7 and three zeros, then 2, 1 and six zeros, then 254 and fifteen bytes of 255;
/// - the cursor reads 7, 258 and -2, and then has read every byte.
#[test]
fn each_number_is_written_little_endian_and_read_back_as_it_was() {
    let mut writer = Writer::default();
    writer.u32(7);
    writer.u64(258);
    writer.i128(-2);
    let bytes = writer.into_bytes();

    let mut expected = vec![7, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 254];
    expected.extend([255; 15]);
    assert_eq!(bytes, expected);
    let mut cursor = Cursor::new(&bytes);
    assert_eq!(cursor.u32(), Some(7));
    assert_eq!(cursor.u64(), Some(258));
    assert_eq!(cursor.i128(), Some(-2));
    assert!(cursor.ended());
}

/// A run of bytes is written after its length, a flag as one byte, and each is read back as it was.
///
/// Scenario: a writer writes the run `ab`, the text `café`, a flag that a thing follows, one that none does, and the byte 9; a cursor reads them back.
///
/// Expected behavior:
/// - each flag gives back the thing that it was written for, or none;
/// - the run's bytes are its length, 2, in eight bytes, then `a` and `b`;
/// - the cursor reads the run, the text, true, false and 9, and then has read every byte.
#[test]
fn a_run_is_written_after_its_length_and_a_flag_as_one_byte() {
    let mut writer = Writer::with_capacity(64);
    writer.run(b"ab");
    writer.run("café".as_bytes());
    assert_eq!(writer.flag(Some('x')), Some('x'));
    assert_eq!(writer.flag(None::<char>), None);
    writer.byte(9);
    let bytes = writer.into_bytes();

    assert_eq!(
        bytes.get(..10),
        Some(&[2, 0, 0, 0, 0, 0, 0, 0, b'a', b'b'][..])
    );
    let mut cursor = Cursor::new(&bytes);
    assert_eq!(cursor.run(), Some(&b"ab"[..]));
    assert_eq!(cursor.text().as_deref(), Some("café"));
    assert_eq!(cursor.flag(), Some(true));
    assert_eq!(cursor.flag(), Some(false));
    assert_eq!(cursor.byte(), Some(9));
    assert!(cursor.ended());
}

/// A read that would pass the end gives none and moves nothing, so the bytes left can still be read.
///
/// Scenario: the bytes are 1, 2 and 3; a cursor asks for four bytes, a number of four bytes, a number of eight bytes, a count, a run, a pass over four, and then two bytes, which leave one; a second cursor over a run whose length, 5, stands before two bytes asks for the run; a third over no byte asks for a byte and a flag.
///
/// Expected behavior:
/// - each of the first six gives none and leaves the cursor at the start, with three bytes left and not ended;
/// - the two bytes are given, and with one byte left the cursor has not ended;
/// - the run cut short gives none and leaves the second cursor at the start;
/// - the byte and the flag past the end give none and leave the third cursor at the start, where it has ended.
#[test]
fn a_read_past_the_end_gives_none_and_moves_nothing() {
    let bytes = [1, 2, 3];
    let mut cursor = Cursor::new(&bytes);

    assert_eq!(cursor.take(4), None);
    assert_eq!(cursor.u32(), None);
    assert_eq!(cursor.u64(), None);
    assert_eq!(cursor.count(), None);
    assert_eq!(cursor.run(), None);
    assert_eq!(cursor.skip(4), None);
    assert_eq!((cursor.position(), cursor.left()), (0, 3));
    assert!(!cursor.ended());
    assert_eq!(cursor.take(2), Some(&bytes[..2]));
    assert_eq!(cursor.left(), 1);
    assert!(!cursor.ended());
    let mut writer = Writer::default();
    writer.count(5);
    writer.extend(b"ab");
    let short = writer.into_bytes();
    let mut second = Cursor::new(&short);
    assert_eq!(second.run(), None);
    assert_eq!(second.position(), 0);
    let mut third = Cursor::new(&[]);
    assert_eq!(third.byte(), None);
    assert_eq!(third.flag(), None);
    assert_eq!(third.position(), 0);
    assert!(third.ended());
}

/// A count is read only where no more things would follow than bytes are left, so that a damaged length asks for nothing that the bytes cannot hold.
///
/// Scenario: three cursors each read a count followed by four bytes: a count of 4, of 5, and of the largest number of eight bytes.
///
/// Expected behavior:
/// - the count of 4 is read;
/// - the counts of 5 and of the largest number are none, each cursor still at the start, and a run read there is none too.
#[test]
fn a_count_past_the_bytes_left_gives_none() {
    let written = |count: u64| {
        let mut writer = Writer::default();
        writer.u64(count);
        writer.extend(b"pkgs");
        writer.into_bytes()
    };

    let held = written(4);
    assert_eq!(Cursor::new(&held).count(), Some(4));
    for count in [5, u64::MAX] {
        let bytes = written(count);
        let mut cursor = Cursor::new(&bytes);
        assert_eq!(cursor.count(), None, "{count}");
        assert_eq!(cursor.position(), 0, "{count}");
        assert_eq!(cursor.run(), None, "{count}");
        assert_eq!(cursor.position(), 0, "{count}");
    }
}

/// A flag is `0` or `1`, and any other byte reads as none; a run that is no UTF-8 reads as no text, though it reads as a run.
///
/// Scenario: a cursor reads a flag from the byte 2; another reads a text and then a run from a run that holds `0xff`.
///
/// Expected behavior:
/// - the flag is none, and the cursor stays at the start;
/// - the text is none, the cursor stays at the start, and the run that follows is `0xff`.
#[test]
fn a_flag_other_than_zero_or_one_and_a_text_that_is_no_utf_8_are_none() {
    let mut flag = Cursor::new(&[2]);
    assert_eq!(flag.flag(), None);
    assert_eq!(flag.position(), 0);

    let mut writer = Writer::default();
    writer.run(b"\xff");
    let bytes = writer.into_bytes();
    let mut cursor = Cursor::new(&bytes);
    assert_eq!(cursor.text(), None);
    assert_eq!(cursor.position(), 0);
    assert_eq!(cursor.run(), Some(&b"\xff"[..]));
}
