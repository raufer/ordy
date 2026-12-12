// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes of a recording kept under a key.
//!
//! The bytes are the major, four bytes; the seal of the rest, the first 8
//! bytes of its SHA-256; then the key; the name; the revision; whether the
//! whole suite ran; each actor, a byte for its kind and its path; the text
//! of the paths; and the ends of the paths, the marks of the uses and the
//! places, each a count and its numbers, the parts of the impact's
//! recording. They are written and read as `encoded` writes and reads: every
//! number little-endian, a count eight bytes, and every run of bytes after
//! its count. Bytes of another major or key, that do not hold their seal,
//! that end before or after the places, or whose parts do not hold together
//! are no recording.

use encoded::{Cursor, Writer};
use facts::seal;
use impact::{Actor, Ran, Recorded, Recording};

/// The major of the bytes that this crate lays out and reads.
const MAJOR: u32 = 1;

/// Where the rest starts: after the major and the seal.
const REST: usize = 4 + 8;

/// Returns `recording` laid out as bytes under `key`, what a run keeps it by.
pub(in crate::cache) fn laid(recording: &Recording, key: &[u8]) -> Vec<u8> {
    let (recorded, parts) = (recording.recorded(), recording.parts());
    let numbers = parts.ends.len() + parts.marks.len() + parts.places.len();
    let mut rest = Writer::with_capacity(parts.paths.len() + 4 * numbers + 64);
    rest.run(key);
    rest.run(recorded.name.as_bytes());
    rest.run(recorded.revision.as_bytes());
    rest.byte(match recorded.ran {
        Ran::Whole => 1,
        Ran::Part => 0,
    });
    rest.count(recorded.actors.len());
    for actor in &recorded.actors {
        let (kind, path) = match actor {
            Actor::Test(path) => (0, path.as_str()),
            Actor::Folder(path) => (1, path.as_str()),
            Actor::Run => (2, ""),
            Actor::File(path) => (3, path.as_str()),
        };
        rest.byte(kind);
        rest.run(path.as_bytes());
    }
    rest.run(parts.paths.as_bytes());
    for numbers in [parts.ends, parts.marks, parts.places] {
        rest.count(numbers.len());
        for number in numbers {
            rest.u32(*number);
        }
    }
    let rest = rest.into_bytes();
    let mut bytes = Writer::with_capacity(REST + rest.len());
    bytes.u32(MAJOR);
    bytes.extend(&seal(&[&rest]));
    bytes.extend(&rest);
    bytes.into_bytes()
}

/// Returns the recording that `bytes` lay out under `key`: none where they
/// are of another major or key, do not hold their seal, or do not hold
/// together.
pub(in crate::cache) fn from_laid(bytes: &[u8], key: &[u8]) -> Option<Recording> {
    let mut cursor = Cursor::new(bytes);
    if cursor.u32()? != MAJOR {
        return None;
    }
    let sealed = cursor.array::<8>()?;
    let rest = bytes.get(REST..)?;
    if cursor.run()? != key || seal(&[rest]) != sealed {
        return None;
    }
    let name = cursor.text()?;
    let revision = cursor.text()?;
    let ran = match cursor.byte()? {
        1 => Ran::Whole,
        0 => Ran::Part,
        _ => return None,
    };
    let actors = (0..cursor.count()?)
        .map(|_| actor(&mut cursor))
        .collect::<Option<_>>()?;
    let paths = cursor.text()?;
    let [ends, marks, places] = [(); 3].map(|()| numbers(&mut cursor));
    let recorded = Recorded {
        name,
        revision,
        ran,
        actors,
    };
    if !cursor.ended() {
        return None;
    }
    Recording::of_parts(recorded, paths, [ends?, marks?, places?])
}

/// Returns the actor that `cursor` reads next.
fn actor(cursor: &mut Cursor<'_>) -> Option<Actor> {
    let kind = cursor.byte()?;
    let path = cursor.text()?;
    match kind {
        0 => Some(Actor::Test(path)),
        1 => Some(Actor::Folder(path)),
        2 => path.is_empty().then_some(Actor::Run),
        3 => Some(Actor::File(path)),
        _ => None,
    }
}

/// Returns the numbers that `cursor` reads next: a count, and that many
/// numbers.
fn numbers(cursor: &mut Cursor<'_>) -> Option<Vec<u32>> {
    let count = cursor.count()?;
    let bytes = cursor.take(count.checked_mul(4)?)?;
    let numbers = bytes.as_chunks::<4>().0.iter();
    Some(numbers.map(|number| u32::from_le_bytes(*number)).collect())
}
