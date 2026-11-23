// SPDX-License-Identifier: MIT OR Apache-2.0
//! Opens bytes as a snapshot: the signature, the major, the minor, the seal, the table, and then every section held to what a reader will trust.
//!
//! Nothing is read before it is held: the major is judged as soon as it is
//! read, the bytes after the seal only once they hold it, and each section
//! only where its entry of the table lies inside the bytes. No step
//! allocates, so no length that the bytes state can ask for memory.

use super::check::checked;
use super::error::{Fault, OpenError};
use super::layout::{
    ENTRY, HEADER, Layout, MAJOR_AT, MINOR_AT, SEALED_FROM, SECTIONS, SIGNATURE, Section, Span,
    TABLE_END, VERSION,
};
use super::read::Sections;
use super::seal::seal;

/// Returns where each section of the snapshot `bytes` lies.
///
/// The major is judged as soon as it is read, and nothing after it is read
/// under another. Then the minor and the seal are read, and the table and
/// the sections only from bytes that hold their seal. What follows the
/// last section is ignored when the minor is later than this reader's,
/// which is what a later minor appends, and refused otherwise.
///
/// # Errors
///
/// Returns [`OpenError::Unrecognised`] for bytes that do not open with the
/// signature, [`OpenError::Unversioned`] for bytes that end before their
/// version does, [`OpenError::UnknownMajor`] for a major other than
/// [`VERSION`]'s, [`OpenError::Corrupt`] for bytes that do not hold their
/// seal, [`OpenError::Malformed`] for a section that holds what the layout
/// does not admit, and [`OpenError::Trailing`] for bytes after the last
/// section of a minor that writes none.
pub(crate) fn opened(bytes: &[u8]) -> Result<Layout, OpenError> {
    if bytes.get(..SIGNATURE.len()) != Some(&SIGNATURE[..]) {
        return Err(OpenError::Unrecognised);
    }
    let Some(major) = number_at::<4>(bytes, MAJOR_AT).map(u32::from_le_bytes) else {
        return Err(OpenError::Unversioned);
    };
    if major != VERSION.major {
        return Err(OpenError::UnknownMajor { major });
    }
    let Some(minor) = number_at::<4>(bytes, MINOR_AT).map(u32::from_le_bytes) else {
        return Err(OpenError::Unversioned);
    };
    let (Some(before), Some(held), Some(after)) = (
        bytes.get(..SEALED_FROM),
        bytes.get(SEALED_FROM..HEADER),
        bytes.get(HEADER..),
    ) else {
        return Err(OpenError::Corrupt);
    };
    if held != seal(before, after) {
        return Err(OpenError::Corrupt);
    }
    let (layout, end) = table(bytes)?;
    // While this reader is of minor 0, no minor is earlier than its own.
    let later = minor > VERSION.minor;
    let trailing = bytes.len().saturating_sub(end);
    if !later && trailing != 0 {
        return Err(OpenError::Trailing {
            minor,
            bytes: trailing,
        });
    }
    checked(&Sections::new(bytes, layout))?;
    Ok(layout)
}

/// Returns the `N` bytes of `bytes` from `at`; none where they end sooner.
fn number_at<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

/// Returns the span that the entry of the table at `at` states; none where
/// its start or its length is past what the machine addresses.
fn entry(bytes: &[u8], at: usize) -> Option<Span> {
    let entry = HEADER.checked_add(at.checked_mul(ENTRY)?)?;
    let start = u64::from_le_bytes(number_at::<8>(bytes, entry)?);
    let length = u64::from_le_bytes(number_at::<8>(bytes, entry.checked_add(8)?)?);
    let start = usize::try_from(start).ok()?;
    let end = start.checked_add(usize::try_from(length).ok()?)?;
    Some(Span { start, end })
}

/// Returns the layout that the table of `bytes` states, each section held
/// to the bytes and to its place after the one before it, and where the
/// last section ends.
fn table(bytes: &[u8]) -> Result<(Layout, usize), OpenError> {
    let mut bounds = [TABLE_END; SECTIONS + 1];
    let mut expected = TABLE_END;
    let ends = bounds.iter_mut().skip(1);
    for ((at, section), end) in Section::ALL.into_iter().enumerate().zip(ends) {
        let refused = |fault| OpenError::Malformed { section, fault };
        let span = entry(bytes, at)
            .filter(|span| span.end <= bytes.len())
            .ok_or_else(|| refused(Fault::OutOfBounds))?;
        if span.start != expected {
            return Err(refused(Fault::Misplaced));
        }
        if section.holds_numbers() && !(span.end - span.start).is_multiple_of(4) {
            return Err(refused(Fault::Ragged));
        }
        *end = span.end;
        expected = span.end;
    }
    Ok((Layout::new(bounds), expected))
}
