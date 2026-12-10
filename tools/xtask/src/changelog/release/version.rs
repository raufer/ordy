// SPDX-License-Identifier: MIT OR Apache-2.0
//! A release's version: three numbers, and for an alpha its number after
//! them; the version that follows one, and their order.
//!
//! Until 1.0 a version is `0.MINOR.PATCH`, as `docs/versioning.md` states:
//! a release that breaks a stable surface raises the minor number, and any
//! other the patch number. An alpha leads to a release: `0.2.0-alpha.1` is
//! the first alpha of `0.2.0`, and comes before it. Python's index spells
//! the same alpha `0.2.0a1` ([`Version::python`]). No version here is a beta
//! or a release candidate: the command makes neither.

use std::cmp::Ordering;
use std::fmt;

/// Names how far a release raises the version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// To the next patch.
    Patch,
    /// To the next minor, with its patch at zero.
    Minor,
}

/// Holds the version of a release: `MAJOR.MINOR.PATCH`, and `-alpha.N`
/// after it for an alpha. Versions order as their numbers do, the major
/// number first; an alpha comes before the release that it leads to, and
/// after a lower alpha of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    /// The major number, `0` until 1.0.
    pub major: u64,
    /// The minor number.
    pub minor: u64,
    /// The patch number.
    pub patch: u64,
    /// The number of the alpha, `N` of `-alpha.N`; none for a release
    /// itself.
    pub alpha: Option<u64>,
}

impl Version {
    /// Reads `text` as three whole numbers joined by `.`, each written in
    /// digits alone with no leading zero, and after them `-alpha.` and one
    /// more such number for an alpha; none for any other text, a beta or a
    /// release candidate among them.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let (numbers, alpha) = match text.split_once('-') {
            Some((numbers, after)) => (numbers, Some(number(after.strip_prefix("alpha.")?)?)),
            None => (text, None),
        };
        let mut numbers = numbers.split('.').map(number);
        let version = Self {
            major: numbers.next()??,
            minor: numbers.next()??,
            patch: numbers.next()??,
            alpha,
        };
        numbers.next().is_none().then_some(version)
    }

    /// Returns the release that this version leads to: the version itself,
    /// or the release that an alpha is an alpha of.
    #[must_use]
    pub const fn release(self) -> Self {
        Self {
            alpha: None,
            ..self
        }
    }

    /// Returns the version as Python's index spells it: an alpha's `-alpha.N`
    /// is `aN` there, as `0.2.0a1` for `0.2.0-alpha.1`, and a release is
    /// spelt alike in both.
    #[must_use]
    pub fn python(self) -> String {
        let Self {
            major,
            minor,
            patch,
            alpha,
        } = self;
        alpha.map_or_else(
            || format!("{major}.{minor}.{patch}"),
            |alpha| format!("{major}.{minor}.{patch}a{alpha}"),
        )
    }

    /// Returns the version of the release that follows this one by `step`.
    /// After an alpha, the next patch is the release that it leads to, and
    /// so is the next minor where that release's patch is zero. None from
    /// 1.0 on, which the page gives no numbering yet.
    #[must_use]
    pub fn next(self, step: Step) -> Option<Self> {
        if self.major != 0 {
            return None;
        }
        let release = self.release();
        Some(match (step, self.alpha) {
            (Step::Patch, Some(_)) => release,
            (Step::Minor, Some(_)) if self.patch == 0 => release,
            (Step::Minor, Some(_) | None) => Self {
                minor: self.minor.checked_add(1)?,
                patch: 0,
                ..release
            },
            (Step::Patch, None) => Self {
                patch: self.patch.checked_add(1)?,
                ..release
            },
        })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        let key = |version: &Self| {
            (
                version.major,
                version.minor,
                version.patch,
                version.alpha.is_none(),
                version.alpha,
            )
        };
        key(self).cmp(&key(other))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(alpha) = self.alpha {
            write!(formatter, "-alpha.{alpha}")?;
        }
        Ok(())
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
mod tests;
