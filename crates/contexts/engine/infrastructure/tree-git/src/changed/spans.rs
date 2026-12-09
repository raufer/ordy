// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of one file's bytes another holds, as git measures it: each file cut into spans, each span counted under a hash of its bytes, and the score of one file taken for another.

/// The modulus of a span's hash.
const HASH_BASE: u32 = 107_927;

/// The most bytes that one span holds.
const LONGEST: u32 = 64;

/// How many of a file's first bytes are looked at for a zero byte, which
/// makes the file binary.
const FIRST_FEW_BYTES: usize = 8000;

/// The score of a file taken whole for another.
pub(super) const MAX_SCORE: u64 = 60_000;

/// The spans of one file's bytes: for each hash of a span, how many bytes
/// the spans of that hash hold, in the order of the hashes; and how many
/// bytes the file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spans {
    /// Each hash, with how many bytes its spans hold.
    counts: Vec<(u32, u64)>,
    /// How many bytes the file holds.
    size: u64,
}

impl Spans {
    /// Returns the spans of `bytes`. A span ends after a line feed or at
    /// its sixty-fourth byte, and the file's last span at its end; in a
    /// file that holds no zero byte among its first 8,000, a carriage
    /// return before a line feed is left out.
    pub(super) fn of(bytes: &[u8]) -> Self {
        let text = !bytes.iter().take(FIRST_FEW_BYTES).any(|byte| *byte == 0);
        let mut spans: Vec<(u32, u64)> = Vec::new();
        let (mut one, mut two, mut length) = (0_u32, 0_u32, 0_u32);
        let mut rest = bytes.iter().peekable();
        while let Some(&byte) = rest.next() {
            if text && byte == b'\r' && rest.peek() == Some(&&b'\n') {
                continue;
            }
            let old = one;
            one = (one << 7) ^ (two >> 25);
            two = (two << 7) ^ (old >> 25);
            one = one.wrapping_add(u32::from(byte));
            length += 1;
            if length < LONGEST && byte != b'\n' {
                continue;
            }
            spans.push((hashed(one, two), u64::from(length)));
            (one, two, length) = (0, 0, 0);
        }
        if length > 0 {
            spans.push((hashed(one, two), u64::from(length)));
        }
        spans.sort_unstable();
        let mut counts: Vec<(u32, u64)> = Vec::with_capacity(spans.len());
        for (hash, count) in spans {
            match counts.last_mut() {
                Some((last, total)) if *last == hash => *total += count,
                Some(_) | None => counts.push((hash, count)),
            }
        }
        Self {
            counts,
            size: bytes.len() as u64,
        }
    }

    /// Returns how many of `destination`'s bytes these spans account for:
    /// for each hash, the lesser of the two counts.
    fn copied_into(&self, destination: &Self) -> u64 {
        let mut copied = 0;
        let mut theirs = destination.counts.iter().peekable();
        for (hash, count) in &self.counts {
            while theirs.next_if(|(other, _)| other < hash).is_some() {}
            if let Some((_, other)) = theirs.next_if(|(other, _)| other == hash) {
                copied += (*count).min(*other);
            }
        }
        copied
    }
}

/// Returns the score of `source` taken for `destination`, out of
/// [`MAX_SCORE`], against `minimum`: none where the larger file is so
/// much larger than the smaller that no score could reach `minimum`, and
/// otherwise the bytes of `destination` that `source` accounts for, in
/// parts of the larger file's size, rounded down. Integers stand for git's
/// floating point, which they equal for any file under some 150 billion
/// bytes.
pub(super) fn score(source: &Spans, destination: &Spans, minimum: u64) -> u64 {
    let larger = source.size.max(destination.size);
    let delta = larger - source.size.min(destination.size);
    let room = u128::from(larger) * u128::from(MAX_SCORE.saturating_sub(minimum));
    if room < u128::from(delta) * u128::from(MAX_SCORE) || destination.size == 0 {
        return 0;
    }
    let copied = u128::from(source.copied_into(destination));
    u64::try_from(copied * u128::from(MAX_SCORE) / u128::from(larger)).unwrap_or(MAX_SCORE)
}

/// Returns the hash of a span from its two accumulators.
const fn hashed(one: u32, two: u32) -> u32 {
    one.wrapping_add(two.wrapping_mul(0x61)) % HASH_BASE
}
