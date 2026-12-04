// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes that a stamp is written in: each field at its own place, as
//! `Stamp::encode` states the order, so that bytes that a cache kept are
//! read back to the same stamp by every later build.

use crate::tree::Stamp;

/// A stamp whose six fields hold six values that no other field holds.
const SIX: Stamp = Stamp {
    size: 0x0101,
    modified: 0x0202,
    changed: 0x0303,
    device: 0x0404,
    record: 0x0505,
    mode: 0x0606,
};

/// A stamp is written with each field at its place, in the stated order.
///
/// Scenario: a stamp whose size, times, device, record and mode each hold a value of their own is encoded.
///
/// Expected behavior:
/// - bytes 0 to 8 hold its size;
/// - bytes 8 to 24 the time its bytes were last changed;
/// - bytes 24 to 40 the time its record was last changed;
/// - bytes 40 to 48 its device;
/// - bytes 48 to 56 its record;
/// - bytes 56 to 60 its mode, and there are 60 bytes in all.
#[test]
fn a_stamp_is_written_with_each_field_at_its_place() {
    let bytes = SIX.encode();

    assert_eq!(bytes.get(0..8), Some(&0x0101_u64.to_le_bytes()[..]), "size");
    assert_eq!(
        bytes.get(8..24),
        Some(&0x0202_i128.to_le_bytes()[..]),
        "the bytes' last change"
    );
    assert_eq!(
        bytes.get(24..40),
        Some(&0x0303_i128.to_le_bytes()[..]),
        "the record's last change"
    );
    assert_eq!(
        bytes.get(40..48),
        Some(&0x0404_u64.to_le_bytes()[..]),
        "device"
    );
    assert_eq!(
        bytes.get(48..56),
        Some(&0x0505_u64.to_le_bytes()[..]),
        "record"
    );
    assert_eq!(
        (bytes.get(56..60), bytes.len()),
        (Some(&0x0606_u32.to_le_bytes()[..]), 60),
        "mode, and 60 bytes in all"
    );
}

/// Bytes laid out field by field, in the stated order, are read to the stamp that they hold.
///
/// Scenario: 60 bytes are made by hand, each field's value at its place in the order that `Stamp::encode` states, and decoded.
///
/// Expected behavior:
/// - the stamp read holds each field's own value.
#[test]
fn bytes_laid_out_field_by_field_are_read_to_the_stamp_they_hold() {
    let mut bytes = [0; Stamp::ENCODED];
    let parts: [(usize, &[u8]); 6] = [
        (0, &0x0101_u64.to_le_bytes()),
        (8, &0x0202_i128.to_le_bytes()),
        (24, &0x0303_i128.to_le_bytes()),
        (40, &0x0404_u64.to_le_bytes()),
        (48, &0x0505_u64.to_le_bytes()),
        (56, &0x0606_u32.to_le_bytes()),
    ];
    for (at, part) in parts {
        bytes[at..at + part.len()].copy_from_slice(part);
    }

    assert_eq!(Stamp::decode(bytes), SIX);
}
