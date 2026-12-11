// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording laid out as bytes, for a run to keep under a key of its own, and read back.
//!
//! The bytes are the major, four bytes; the seal of the rest, the first 8
//! bytes of its SHA-256; then the key; the name; the revision; whether the
//! whole suite ran; each actor, a byte for its kind and its path; the text
//! of the paths; and the ends of the paths, the marks of the uses and the
//! places, each a count and its numbers. Every number is little-endian,
//! a count is eight bytes, and every run of bytes follows its count. Bytes of another major or
//! key, that do not hold their seal, that end before or after the places,
//! or whose ends, marks and paths do not hold together, are no recording.

use facts::seal;

use super::asked::{Recording, end_of};
use super::recorded::{Actor, Ran, Recorded};

/// The major of the bytes that this crate lays out and reads.
const MAJOR: u32 = 1;

/// Where the rest starts: after the major and the seal.
const REST: usize = 4 + 8;

impl Recording {
    /// Returns the recording laid out as bytes under `key`, what the caller keeps it by.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_impact::{Ran, Recorded, Recording};
    ///
    /// let recorded = Recorded { name: "r7".to_owned(), revision: "9a0b".to_owned(), ran: Ran::Whole, actors: Vec::new() };
    /// let recording = Recording::new(recorded, []);
    ///
    /// let bytes = recording.laid(b"key");
    /// assert_eq!(Recording::from_laid(&bytes, b"key"), Some(recording));
    /// assert_eq!(Recording::from_laid(&bytes, b"other"), None);
    /// ```
    #[must_use]
    pub fn laid(&self, key: &[u8]) -> Vec<u8> {
        let mut rest = Vec::with_capacity(
            self.paths.len() + 4 * (self.ends.len() + self.marks.len() + self.places.len()) + 64,
        );
        run(&mut rest, key);
        run(&mut rest, self.recorded.name.as_bytes());
        run(&mut rest, self.recorded.revision.as_bytes());
        rest.push(match self.recorded.ran {
            Ran::Whole => 1,
            Ran::Part => 0,
        });
        count(&mut rest, self.recorded.actors.len());
        for actor in &self.recorded.actors {
            let (kind, path) = match actor {
                Actor::Test(path) => (0, path.as_str()),
                Actor::Folder(path) => (1, path.as_str()),
                Actor::Run => (2, ""),
                Actor::File(path) => (3, path.as_str()),
            };
            rest.push(kind);
            run(&mut rest, path.as_bytes());
        }
        run(&mut rest, self.paths.as_bytes());
        for numbers in [&self.ends, &self.marks, &self.places] {
            count(&mut rest, numbers.len());
            for number in numbers {
                rest.extend(number.to_le_bytes());
            }
        }
        let mut bytes = Vec::with_capacity(REST + rest.len());
        bytes.extend(MAJOR.to_le_bytes());
        bytes.extend(seal(&[&rest]));
        bytes.extend(rest);
        bytes
    }

    /// Returns the recording that `bytes` lay out under `key`: none where they are of another major or key, do not hold their seal, or do not hold together.
    #[must_use]
    pub fn from_laid(bytes: &[u8], key: &[u8]) -> Option<Self> {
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
        let paths = String::from_utf8(cursor.run()?.to_vec()).ok()?;
        let [ends, marks, places] = [(); 3].map(|()| numbers(&mut cursor));
        let recording = Self {
            recorded: Recorded {
                name,
                revision,
                ran,
                actors,
            },
            paths,
            ends: ends?,
            marks: marks?,
            places: places?,
        };
        (cursor.ended() && recording.holds()).then_some(recording)
    }

    /// Returns whether the recording holds together: the last end closes the text of the paths, the marks are four for a path and the last closes the places, every path and use is found where its ends and marks say, and the paths stand in their order once each.
    fn holds(&self) -> bool {
        let last = |ends: &[u32]| ends.last().map_or(0, |end| end_of(*end));
        last(&self.ends) == self.paths.len()
            && self.marks.len() == self.ends.len() * 4
            && last(&self.marks) == self.places.len()
            && self.paths().count() == self.len()
            && self
                .paths()
                .zip(self.paths().skip(1))
                .all(|(one, next)| one.path < next.path)
    }
}

/// Writes `count`, eight bytes, to `bytes`.
fn count(bytes: &mut Vec<u8>, count: usize) {
    bytes.extend(u64::try_from(count).unwrap_or(u64::MAX).to_le_bytes());
}

/// Writes `run`, after its count, to `bytes`.
fn run(bytes: &mut Vec<u8>, run: &[u8]) {
    count(bytes, run.len());
    bytes.extend(run);
}

/// Reads laid-out bytes from the start: a read past their end gives none.
struct Cursor<'b> {
    /// The bytes not yet read.
    rest: &'b [u8],
}

impl<'b> Cursor<'b> {
    /// Returns a cursor at the start of `bytes`.
    const fn new(bytes: &'b [u8]) -> Self {
        Self { rest: bytes }
    }

    /// Returns the next `length` bytes.
    fn take(&mut self, length: usize) -> Option<&'b [u8]> {
        let (taken, rest) = self.rest.split_at_checked(length)?;
        self.rest = rest;
        Some(taken)
    }

    /// Returns the next `N` bytes.
    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    /// Returns the next byte.
    fn byte(&mut self) -> Option<u8> {
        self.array().map(|[byte]: [u8; 1]| byte)
    }

    /// Returns the next number of four bytes.
    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    /// Returns the next count: none where more would follow than bytes are left.
    fn count(&mut self) -> Option<usize> {
        let count = usize::try_from(u64::from_le_bytes(self.array()?)).ok()?;
        (count <= self.rest.len()).then_some(count)
    }

    /// Returns the next run of bytes.
    fn run(&mut self) -> Option<&'b [u8]> {
        let length = self.count()?;
        self.take(length)
    }

    /// Returns the next run of bytes as a text: none where it is no UTF-8.
    fn text(&mut self) -> Option<String> {
        String::from_utf8(self.run()?.to_vec()).ok()
    }

    /// Returns whether every byte has been read.
    const fn ended(&self) -> bool {
        self.rest.is_empty()
    }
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

/// Returns the numbers that `cursor` reads next: a count, and that many numbers.
fn numbers(cursor: &mut Cursor<'_>) -> Option<Vec<u32>> {
    let count = cursor.count()?;
    let bytes = cursor.take(count.checked_mul(4)?)?;
    Some(
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| u32::from_le_bytes(*chunk))
            .collect(),
    )
}
