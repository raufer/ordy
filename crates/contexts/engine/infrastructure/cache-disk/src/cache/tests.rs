// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pack's codec: what is written is read back, and bytes that are no
//! pack are read as none, whatever is wrong with them.

use std::collections::BTreeMap;

use ports::Stamp;

use super::pack::{Content, Pack, sealed, written};

/// The stamp of the checks' one stamped path.
const STAMP: Stamp = Stamp {
    size: 6,
    modified: 1_000_000_000_000_000_000,
    changed: 1_000_000_000_000_000_001,
    device: 7,
    record: 8,
    mode: 0o100_644,
};

/// Returns the bytes of a pack of two facts, `a.py` kept with a stamp and
/// `b.py` with none, written by a run that began at the second
/// `2_000_000_000`.
fn two() -> Vec<u8> {
    let facts: BTreeMap<Content, &[u8]> =
        BTreeMap::from([([1; 32], &b"one"[..]), ([2; 32], &b"two!"[..])]);
    let paths = BTreeMap::from([
        (b"a.py".to_vec(), ([1; 32], Some(STAMP))),
        (b"b.py".to_vec(), ([2; 32], None)),
    ]);
    written(2_000_000_000_000_000_000, &facts, &paths).expect("two facts are counted")
}

/// A pack written is read back as written.
///
/// Scenario: a pack of two facts, one path kept with a stamp and one with none, is written and read.
///
/// Expected behavior:
/// - it is read, with the time at which its run began;
/// - each content id gives its facts, and another gives none;
/// - each path gives its content id and its stamp, or none, and another path gives nothing;
/// - with its paths dropped, it gives the facts and no path.
#[test]
fn a_pack_written_is_read_back_as_written() {
    let pack = Pack::read(two()).expect("the pack is read");

    assert_eq!(
        pack.begun, 2_000_000_000_000_000_000,
        "the time at which its run began"
    );
    assert_eq!(
        (
            pack.facts(&[1; 32]),
            pack.facts(&[2; 32]),
            pack.facts(&[3; 32])
        ),
        (Some(&b"one"[..]), Some(&b"two!"[..]), None),
        "each content id gives its facts, and another gives none"
    );
    assert_eq!(
        (pack.path(b"a.py"), pack.path(b"b.py"), pack.path(b"c.py")),
        (Some(([1; 32], Some(STAMP))), Some(([2; 32], None)), None),
        "each path gives its content id and its stamp"
    );
    let seeded = pack.without_paths();
    assert_eq!(
        (seeded.facts(&[1; 32]), seeded.path(b"a.py"), seeded.sizes()),
        (Some(&b"one"[..]), None, (2, 0)),
        "with its paths dropped, it gives the facts and no path"
    );
}

/// A pack with any byte changed, or cut short anywhere, is no pack.
///
/// Scenario: each byte of a pack of two facts is changed in turn, and the pack is cut short at each length below its own, and each is read.
///
/// Expected behavior:
/// - every pack with a byte changed is read as none;
/// - every pack cut short is read as none.
#[test]
fn a_pack_with_any_byte_changed_or_cut_short_is_no_pack() {
    let bytes = two();

    let changed: Vec<usize> = (0..bytes.len())
        .filter(|at| {
            let mut damaged = bytes.clone();
            damaged
                .get_mut(*at)
                .into_iter()
                .for_each(|byte| *byte ^= 0x40);
            Pack::read(damaged).is_some()
        })
        .collect();
    let cut: Vec<usize> = (0..bytes.len())
        .filter(|length| Pack::read(bytes.get(..*length).unwrap_or_default().to_vec()).is_some())
        .collect();

    assert_eq!(
        changed,
        Vec::<usize>::new(),
        "every pack with a byte changed is read as none"
    );
    assert_eq!(
        cut,
        Vec::<usize>::new(),
        "every pack cut short is read as none"
    );
}

/// Returns `body` sealed as a pack of `major`.
fn resealed(major: u32, body: &[u8]) -> Vec<u8> {
    let mut bytes = major.to_le_bytes().to_vec();
    bytes.extend(sealed(&major.to_le_bytes(), body));
    bytes.extend(body);
    bytes
}

/// A sealed pack of another major, out of order, or with bytes past its end is no pack.
///
/// Scenario: a pack of two facts is sealed anew as major 2; its two facts' table entries are swapped and it is sealed anew; its two paths' entries are swapped and it is sealed anew; and a byte is added at its end and it is sealed anew.
///
/// Expected behavior:
/// - the pack of another major is read as none;
/// - the pack whose facts are out of order is read as none;
/// - the pack whose paths are out of order is read as none;
/// - the pack with a byte past its facts is read as none;
/// - the pack sealed anew as it was is read.
#[test]
fn a_sealed_pack_of_another_major_out_of_order_or_too_long_is_no_pack() {
    let body = two().split_off(12);
    let swapped = |first: std::ops::Range<usize>, second: std::ops::Range<usize>| {
        let mut swapped = body.clone();
        let (one, other) = (
            body.get(first.clone()).unwrap_or_default(),
            body.get(second.clone()).unwrap_or_default(),
        );
        swapped.splice(second, one.iter().copied());
        swapped.splice(first, other.iter().copied());
        swapped
    };
    // The facts' table: the time (16), the count (4), then two entries of 36.
    let facts = swapped(20..56, 56..92);
    // The paths' table: the count (4), then `a.py` (4 + 4 + 32 + 1 + 60) and `b.py` (4 + 4 + 32 + 1).
    let paths = {
        let mut moved = body.get(..96).unwrap_or_default().to_vec();
        moved.extend(body.get(197..238).unwrap_or_default());
        moved.extend(body.get(96..197).unwrap_or_default());
        moved.extend(body.get(238..).unwrap_or_default());
        moved
    };
    let mut longer = body.clone();
    longer.push(0);

    assert!(
        Pack::read(resealed(2, &body)).is_none(),
        "the pack of another major is read as none"
    );
    assert!(
        Pack::read(resealed(1, &facts)).is_none(),
        "the pack whose facts are out of order is read as none"
    );
    assert!(
        Pack::read(resealed(1, &paths)).is_none(),
        "the pack whose paths are out of order is read as none"
    );
    assert!(
        Pack::read(resealed(1, &longer)).is_none(),
        "the pack with a byte past its facts is read as none"
    );
    assert!(
        Pack::read(resealed(1, &body)).is_some(),
        "the pack sealed anew as it was is read"
    );
}
