// SPDX-License-Identifier: MIT OR Apache-2.0
//! The memory of a tree's folders, by hand: written and read back, its
//! bytes pinned, and bytes that are no memory read as none.

use std::collections::BTreeMap;

use ports::Stamp;

use super::What;
use super::memory::{Folder, decoded, encoded};

/// The bytes of the memory of `two`, kept by a run that began at 5 s, as
/// the major 1 writes them, in hexadecimal.
const PINNED: [&str; 9] = [
    "01000000b1b6a23a993eb41f00f2052a01000000000000000000000002000000",
    "0000000000000000000000000100000000000000020000000000000000000000",
    "0000000003000000000000000000000000000000040000000000000005000000",
    "0000000006000000010a000000000000002e67697469676e6f72650400000000",
    "000000000a000000000000002e67697469676e6f726502010000000000000061",
    "0101000000000000006c03010000000000000070010000000000000061070000",
    "0000000000080000000000000000000000000000000900000000000000000000",
    "00000000000a000000000000000b000000000000000c00000000010000000000",
    "00000004000000000000006d2e7079",
];

/// Returns the bytes that `hexadecimal`'s lines spell, two digits a byte.
fn spelled(hexadecimal: &[&str]) -> Vec<u8> {
    let digits = hexadecimal.concat().into_bytes();
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// Returns a stamp whose fields count from `first`.
fn stamp(first: u32) -> Stamp {
    Stamp {
        size: u64::from(first),
        modified: i128::from(first) + 1,
        changed: i128::from(first) + 2,
        device: u64::from(first) + 3,
        record: u64::from(first) + 4,
        mode: first + 5,
    }
}

/// Returns two folders: the top, which names its exclude rules and holds a
/// file, a folder, a link and something else; and the folder `a`, which
/// holds one file.
fn two() -> Vec<Folder> {
    vec![
        Folder {
            path: Vec::new(),
            stamp: stamp(1),
            rules: Some(b".gitignore".to_vec()),
            names: BTreeMap::from([
                (b".gitignore".to_vec(), What::File),
                (b"a".to_vec(), What::Folder),
                (b"l".to_vec(), What::Link),
                (b"p".to_vec(), What::Other),
            ]),
        },
        Folder {
            path: b"a".to_vec(),
            stamp: stamp(7),
            rules: None,
            names: BTreeMap::from([(b"m.py".to_vec(), What::File)]),
        },
    ]
}

/// A memory is written in its pinned bytes and read back as it was kept.
///
/// Scenario: the memory of two folders, kept by a run that began at 5 s, is written; the pinned bytes are read.
///
/// Expected behavior:
/// - the bytes written are the pinned bytes, 271 of them;
/// - the pinned bytes are read to the run's start and the two folders, each field as kept.
#[test]
fn a_memory_is_written_in_its_pinned_bytes_and_read_back_as_kept() {
    let written = encoded(5_000_000_000, &two());
    let pinned = spelled(&PINNED);

    assert_eq!((written.len(), &written), (271, &pinned));
    assert_eq!(decoded(&pinned), Some((5_000_000_000, two())));
}

/// Bytes with any byte changed, cut short anywhere, or with a byte past their end, are no memory.
///
/// Scenario: each byte of the pinned memory is changed in turn; it is cut short at each length below its own; and a byte is added at its end and the bytes sealed anew.
///
/// Expected behavior:
/// - no changed byte leaves a memory;
/// - no length below its own leaves one;
/// - a byte past its end, sealed anew, leaves none.
#[test]
fn bytes_damaged_in_any_way_are_no_memory() {
    let pinned = spelled(&PINNED);

    let changed: Vec<usize> = (0..pinned.len())
        .filter(|at| {
            let mut damaged = pinned.clone();
            damaged[*at] ^= 0x10;
            decoded(&damaged).is_some()
        })
        .collect();
    let cut: Vec<usize> = (0..pinned.len())
        .filter(|length| decoded(&pinned[..*length]).is_some())
        .collect();
    let mut body = pinned[12..].to_vec();
    body.push(0);
    let mut longer = pinned[..4].to_vec();
    longer.extend(facts::seal(&[&pinned[..4], &body]));
    longer.extend(body);

    assert_eq!(changed, Vec::<usize>::new());
    assert_eq!(cut, Vec::<usize>::new());
    assert_eq!(decoded(&longer), None);
}

/// Bytes whose flag of a folder's rules is neither 0 nor 1 are no memory, though their seal holds.
///
/// Scenario: in the pinned memory, the byte that says whether the top names its exclude rules, after the major (4), the seal (8), the run's start (16), the count (8), the top's path (8) and its stamp (60), is set to 2, and the bytes are sealed anew.
///
/// Expected behavior:
/// - the byte as pinned is 1;
/// - the bytes whose flag is 2 are no memory.
#[test]
fn bytes_whose_flag_of_rules_is_neither_0_nor_1_are_no_memory() {
    let pinned = spelled(&PINNED);
    let mut body = pinned[12..].to_vec();
    body[104 - 12] = 2;
    let mut flagged = pinned[..4].to_vec();
    flagged.extend(facts::seal(&[&pinned[..4], &body]));
    flagged.extend(body);

    let read = decoded(&flagged);

    assert_eq!(pinned[104], 1);
    assert_eq!(read, None);
}
