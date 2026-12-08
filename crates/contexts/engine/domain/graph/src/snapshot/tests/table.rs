// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of a snapshot held to its bytes: an entry that leaves them, a section out of its place, bytes after the last section, and a section of numbers of a ragged length, each planted in the small graph's snapshot and sealed again.

use super::sample::{parts, resealed};
use crate::Section::{
    ExternalLoads, ExternalNameText, LabelText, MissingFails, MissingLoads, MissingNameText,
    ModuleNameText, PathText, UnitNameText,
};
use crate::{Fault, OpenError, Section, Snapshot};

/// Returns why `bytes`, with the eight bytes at `at` set to `number` and
/// sealed again, do not open; none where they open.
fn refusal_with_number_at(mut bytes: Vec<u8>, at: usize, number: u64) -> Option<OpenError> {
    bytes[at..at + 8].copy_from_slice(&number.to_le_bytes());
    Snapshot::open(resealed(bytes)).err()
}

/// An entry of the table that leaves the bytes is refused as out of bounds, whatever number it states.
///
/// Scenario: the members are the start and the length of each of the 32 entries of the small graph's table, 64 numbers, each set in turn to 914, the snapshot's length; to 915; to 2 to the power of 63; and to the largest number of 8 bytes; and the snapshot sealed again each time. Every section of the small graph holds a byte, so each of the 256 entries ends past the bytes.
///
/// Expected behavior:
/// - each change is refused as `OutOfBounds`, at the entry's own section.
#[test]
fn an_entry_of_the_table_that_leaves_the_bytes_is_refused_as_out_of_bounds() {
    let whole = parts().assembled();

    for (entry, section) in Section::ALL.into_iter().enumerate() {
        for at in [28 + 16 * entry, 36 + 16 * entry] {
            for number in [914, 915, 1 << 63, u64::MAX] {
                let opened = refusal_with_number_at(whole.clone(), at, number);

                let fault = Fault::OutOfBounds;
                let refused = OpenError::Malformed { section, fault };
                assert_eq!(opened, Some(refused), "{section:?} at {at}: {number}");
            }
        }
    }
}

/// A section that does not start where the one before it ends is refused as misplaced, and bytes after the last as trailing.
///
/// Scenario: the members are the 32 sections of the small graph, the start of each set in turn to one byte earlier, which keeps the section inside the bytes, and the snapshot sealed again; then the whole snapshot with one byte appended, sealed again.
///
/// Expected behavior:
/// - each start one byte earlier is refused as `Misplaced`, at its section;
/// - the appended byte is refused as `Trailing`: 1 byte after the last section of minor 0.
#[test]
fn a_section_out_of_its_place_is_refused_as_misplaced_and_bytes_after_the_last_as_trailing() {
    let whole = parts().assembled();
    let mut start = 540;

    for (entry, (section, part)) in Section::ALL.into_iter().zip(parts().0).enumerate() {
        let opened = refusal_with_number_at(whole.clone(), 28 + 16 * entry, start - 1);

        let fault = Fault::Misplaced;
        let refused = OpenError::Malformed { section, fault };
        assert_eq!(opened, Some(refused), "{section:?}");
        start += part.len() as u64;
    }
    let mut longer = whole;
    longer.push(0);
    let refused = OpenError::Trailing { minor: 0, bytes: 1 };
    assert_eq!(Snapshot::open(resealed(longer)).err(), Some(refused));
}

/// A section of numbers whose length is no multiple of 4 is refused as ragged, and a section of bytes of any length is not.
///
/// Scenario: the members are the 32 sections of the small graph, the length of each made one byte less in turn, in its entry of the table alone, and the snapshot sealed again. The section after a shortened one then starts one byte late, and the bytes end one byte after a shortened last one.
///
/// Expected behavior:
/// - each of the first 22 sections, those of numbers, is refused as `Ragged`, at the section itself;
/// - each of the next 9 sections, of bytes, is refused as `Misplaced`, at the section after it, and the last as `Trailing`, of 1 byte after it.
#[test]
fn a_section_of_numbers_of_a_ragged_length_is_refused_and_a_section_of_bytes_is_not() {
    let whole = parts().assembled();
    let malformed = |section, fault| OpenError::Malformed { section, fault };
    let after_bytes = [
        malformed(ExternalLoads, Fault::Misplaced),
        malformed(MissingLoads, Fault::Misplaced),
        malformed(MissingFails, Fault::Misplaced),
        malformed(PathText, Fault::Misplaced),
        malformed(LabelText, Fault::Misplaced),
        malformed(UnitNameText, Fault::Misplaced),
        malformed(ModuleNameText, Fault::Misplaced),
        malformed(ExternalNameText, Fault::Misplaced),
        malformed(MissingNameText, Fault::Misplaced),
        OpenError::Trailing { minor: 0, bytes: 1 },
    ];

    for (entry, (section, part)) in Section::ALL.into_iter().zip(parts().0).enumerate() {
        let shorter = part.len() as u64 - 1;
        let opened = refusal_with_number_at(whole.clone(), 36 + 16 * entry, shorter);

        let refused = match entry.checked_sub(22) {
            None => malformed(section, Fault::Ragged),
            Some(of_bytes) => after_bytes[of_bytes],
        };
        assert_eq!(opened, Some(refused), "{section:?}");
    }
}

/// After the seal, the table is held first, then the bytes after the last section, then the sections.
///
/// Scenario: the members are 3 snapshots of the small graph, each sealed again. The first holds three faults: the start of its second section one byte early, one byte appended after its last section, and a kind of 2 in the first byte of its kinds, at byte 820. The second holds the last two, and the third the kind of 2 alone.
///
/// Expected behavior:
/// - the first is refused as `Misplaced`, at its second section;
/// - the second as `Trailing`, of 1 byte under the minor 0;
/// - the third as `Unknown`, at the kinds.
#[test]
fn after_the_seal_the_table_is_held_first_then_the_trailing_bytes_then_the_sections() {
    let mut unknown = parts().assembled();
    unknown[820] = 2;
    let mut trailing = unknown.clone();
    trailing.push(0);

    let misplaced = refusal_with_number_at(trailing.clone(), 28 + 16, 555);

    let malformed = |section, fault| OpenError::Malformed { section, fault };
    assert_eq!(
        misplaced,
        Some(malformed(Section::RowOffsets, Fault::Misplaced))
    );
    assert_eq!(
        Snapshot::open(resealed(trailing)).err(),
        Some(OpenError::Trailing { minor: 0, bytes: 1 })
    );
    assert_eq!(
        Snapshot::open(resealed(unknown)).err(),
        Some(malformed(Section::Kinds, Fault::Unknown))
    );
}
