// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers that perch gave, kept under the target directory, so that a
//! question that did not change is never paid for twice.
//!
//! An answer is what one rule was answered of one file. Its key is a digest
//! of everything that decides it: the file's path and text, the rule as
//! perch is shown it, the rule's document, perch's version, the endpoint
//! and the model. A change to any of them is another key, and the file is
//! asked again; a change to a rule's floor is not, since the floor is
//! applied to the kept probabilities.
//!
//! An entry that cannot be read is no entry: the worst that a damaged one
//! does is cost one more scan. Git ignores the target directory, and
//! nothing here is tracked.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::semantic::perch::{Answer, Ruled};
use crate::system::System;

/// Returns a digest of `parts`, as 32 hexadecimal digits: two 64-bit
/// FNV-1a hashes from two starts, over each part's length and bytes, so
/// that no two lists of parts share their bytes.
#[must_use]
pub fn digest(parts: &[&str]) -> String {
    let hash = |start: u64| {
        let mut hash = start;
        let mut feed = |bytes: &[u8]| {
            for byte in bytes {
                hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for part in parts {
            feed(&part.len().to_le_bytes());
            feed(part.as_bytes());
        }
        hash
    };
    format!(
        "{:016x}{:016x}",
        hash(0xcbf2_9ce4_8422_2325),
        hash(0x6c62_272e_07bb_0142)
    )
}

/// Holds where the answers are kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    folder: PathBuf,
}

impl Kept {
    /// Returns the answers kept under `scratch`.
    #[must_use]
    pub fn under(scratch: &Path) -> Self {
        Self {
            folder: scratch.join("answers"),
        }
    }

    /// The entry of `key`.
    fn entry(&self, key: &str) -> PathBuf {
        self.folder.join(format!("{key}.json"))
    }

    /// Returns the answer kept under `key` for the rule `rule`, if one
    /// reads.
    #[must_use]
    pub fn recall(&self, system: &dyn System, key: &str, rule: &str) -> Option<Ruled> {
        // An entry that is not JSON keeps no answer, and the model is asked again.
        let entry: Value = serde_json::from_str(&system.read(&self.entry(key)).ok()?).ok()?;
        let answers = entry
            .get("answers")?
            .as_array()?
            .iter()
            .map(|answer| {
                Some(Answer {
                    unit: answer.get("unit")?.as_str()?.to_owned(),
                    line: u32::try_from(answer.get("line")?.as_u64()?).ok()?,
                    sure: u32::try_from(answer.get("sure")?.as_u64()?).ok()?,
                })
            })
            .collect::<Option<Vec<Answer>>>()?;
        Some(Ruled {
            rule: rule.to_owned(),
            read: u32::try_from(entry.get("read")?.as_u64()?).ok()?,
            answers,
        })
    }

    /// Keeps `ruled` under `key`. An answer that cannot be written is not
    /// kept, and the next run asks again.
    pub fn keep(&self, system: &dyn System, key: &str, ruled: &Ruled) {
        let answers: Vec<Value> = ruled
            .answers
            .iter()
            .map(|answer| json!({"unit": answer.unit, "line": answer.line, "sure": answer.sure}))
            .collect();
        let entry = json!({"read": ruled.read, "answers": answers});
        // Not kept is asked again: the failure costs a scan, and nothing else.
        let _ = system.write(&self.entry(key), &entry.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::digest;

    /// A digest tells apart two lists that share their bytes.
    ///
    /// Scenario: four digests are taken: of `["ab", "c"]`, of `["a", "bc"]`,
    /// of `["abc"]`, and of `["ab", "c"]` again.
    ///
    /// Expected behavior:
    /// - the first digest is 32 characters long;
    /// - each of its characters is a hexadecimal digit;
    /// - the fourth digest equals the first;
    /// - the second differs from the first;
    /// - the third differs from the first;
    /// - the third differs from the second.
    #[test]
    fn a_digest_tells_apart_two_lists_that_share_their_bytes() {
        let [first, second, third, fourth] = [
            digest(&["ab", "c"]),
            digest(&["a", "bc"]),
            digest(&["abc"]),
            digest(&["ab", "c"]),
        ];

        assert_eq!(first.len(), 32);
        assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(fourth, first);
        assert_ne!(second, first);
        assert_ne!(third, first);
        assert_ne!(third, second);
    }

    /// A digest is the same on every machine and in every run.
    ///
    /// Scenario: the digest is taken of no part at all: each half is then
    /// its hash's start, the first the standard start of 64-bit FNV-1a.
    ///
    /// Expected behavior:
    /// - the digest is `cbf29ce4842223256c62272e07bb0142`.
    #[test]
    fn a_digest_is_the_same_in_every_run() {
        assert_eq!(digest(&[]), "cbf29ce4842223256c62272e07bb0142");
    }
}
