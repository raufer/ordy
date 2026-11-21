// SPDX-License-Identifier: MIT OR Apache-2.0
//! A release's version: three numbers, the one that follows it, and their
//! order.
//!
//! Until 1.0 a version is `0.MINOR.PATCH`, as `docs/versioning.md` states:
//! a release that breaks a stable surface raises the minor number, and any
//! other the patch number. No version here carries a pre-release: a
//! pre-release gathers nothing, and its files wait for the release itself.

use std::fmt;

/// Names how far a release raises the version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// To the next patch.
    Patch,
    /// To the next minor, with its patch at zero.
    Minor,
}

/// Holds the version of a release: `MAJOR.MINOR.PATCH`. Versions order as
/// their numbers do, the major number first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    /// The major number, `0` until 1.0.
    pub major: u64,
    /// The minor number.
    pub minor: u64,
    /// The patch number.
    pub patch: u64,
}

impl Version {
    /// Reads `text` as three whole numbers joined by `.`, each written in
    /// digits alone with no leading zero; none for any other text, a
    /// pre-release among them.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let mut numbers = text.split('.').map(number);
        let version = Self {
            major: numbers.next()??,
            minor: numbers.next()??,
            patch: numbers.next()??,
        };
        numbers.next().is_none().then_some(version)
    }

    /// Returns the version of the release that follows this one by `step`.
    /// None from 1.0 on, which the page gives no numbering yet.
    #[must_use]
    pub fn next(self, step: Step) -> Option<Self> {
        if self.major != 0 {
            return None;
        }
        Some(match step {
            Step::Minor => Self {
                major: 0,
                minor: self.minor.checked_add(1)?,
                patch: 0,
            },
            Step::Patch => Self {
                major: 0,
                minor: self.minor,
                patch: self.patch.checked_add(1)?,
            },
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Reads one number of a version: digits alone, with no leading zero.
fn number(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading = text.len() > 1 && text.starts_with('0');
    if digits && !leading {
        text.parse().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{Step, Version};

    /// Returns the version of three numbers.
    const fn version(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    /// A version reads as three numbers joined by `.`, and prints as it reads.
    ///
    /// Scenario: `0.1.0`, `0.12.3` and `1.0.0` are read, and each is printed again.
    ///
    /// Expected behavior:
    /// - they read as the numbers 0, 1, 0; then 0, 12, 3; then 1, 0, 0;
    /// - each prints as the text it was read from.
    #[test]
    fn a_version_reads_as_three_numbers_and_prints_as_it_reads() {
        assert_eq!(Version::read("0.1.0"), Some(version(0, 1, 0)));
        assert_eq!(Version::read("0.12.3"), Some(version(0, 12, 3)));
        assert_eq!(Version::read("1.0.0"), Some(version(1, 0, 0)));
        assert_eq!(version(0, 1, 0).to_string(), "0.1.0");
        assert_eq!(version(0, 12, 3).to_string(), "0.12.3");
        assert_eq!(version(1, 0, 0).to_string(), "1.0.0");
    }

    /// A text that is not three numbers in digits alone is no version.
    ///
    /// Scenario: nine texts are read: two numbers, four numbers, an empty part, a pre-release, a build, a leading zero, a sign, a space, and a number too large to hold.
    ///
    /// Expected behavior:
    /// - none of `0.1`, `0.1.0.0`, `0..1`, `0.2.0-rc.1`, `0.2.0+build`, `0.01.0`, `0.+1.0`, `0.1.0 ` and `0.1.99999999999999999999` reads as a version.
    #[test]
    fn a_text_that_is_not_three_numbers_is_no_version() {
        for text in [
            "0.1",
            "0.1.0.0",
            "0..1",
            "0.2.0-rc.1",
            "0.2.0+build",
            "0.01.0",
            "0.+1.0",
            "0.1.0 ",
            "0.1.99999999999999999999",
        ] {
            assert_eq!(Version::read(text), None, "{text}");
        }
    }

    /// The version that follows is the next patch, or the next minor with its patch at zero, and none from 1.0 on.
    ///
    /// Scenario: the version after `0.1.0` and after `0.2.9` is asked for, as a patch and as a minor; then the version after `1.0.0`, each way.
    ///
    /// Expected behavior:
    /// - after `0.1.0` come `0.1.1` and `0.2.0`;
    /// - after `0.2.9` come `0.2.10` and `0.3.0`;
    /// - after `1.0.0` comes none, as a patch or as a minor.
    #[test]
    fn the_version_that_follows_is_the_next_patch_or_the_next_minor() {
        assert_eq!(version(0, 1, 0).next(Step::Patch), Some(version(0, 1, 1)));
        assert_eq!(version(0, 1, 0).next(Step::Minor), Some(version(0, 2, 0)));
        assert_eq!(version(0, 2, 9).next(Step::Patch), Some(version(0, 2, 10)));
        assert_eq!(version(0, 2, 9).next(Step::Minor), Some(version(0, 3, 0)));
        assert_eq!(version(1, 0, 0).next(Step::Patch), None);
        assert_eq!(version(1, 0, 0).next(Step::Minor), None);
    }

    /// Versions order as their numbers do, and not as their texts do.
    ///
    /// Scenario: `0.9.0`, `0.10.0`, `0.10.1` and `1.0.0` are compared, each with the next.
    ///
    /// Expected behavior:
    /// - `0.9.0` is before `0.10.0`, which is before `0.10.1`, which is before `1.0.0`.
    #[test]
    fn versions_order_as_their_numbers_do() {
        assert!(version(0, 9, 0) < version(0, 10, 0));
        assert!(version(0, 10, 0) < version(0, 10, 1));
        assert!(version(0, 10, 1) < version(1, 0, 0));
    }
}
