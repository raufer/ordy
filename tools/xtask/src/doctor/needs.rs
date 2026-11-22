// SPDX-License-Identifier: MIT OR Apache-2.0
//! The programs that a command of the tool needs and that no archive of the
//! table installs, each at a least version: `[package.metadata.needs]` of
//! this crate's manifest, read by the TOML parser. `doctor` holds each to
//! it where it is present: a program that reports a lower version is a
//! finding of `PIN-001` at its line, a program with no least version is one
//! at the table's, and a program that cannot start or reports no version
//! has failed. A program that is missing is a note, since only its command
//! needs it, and that command fails without it. A version is compared
//! number by number, and a pre-release (`2.92.0-rc1`) stands below its
//! release. The one such program is `gh`, which `cargo xtask land` asks
//! GitHub through; a runner of GitHub's ships it.

use std::cmp::Ordering;
use std::path::Path;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::{Finding, Outcome, ToolFailure};
use crate::system::{Invocation, RunError, System};

use super::{LINT, line_of, version};

/// The table of the manifest that holds the least versions.
pub const TABLE: &str = "[package.metadata.needs]";

/// Names each program that a command of the tool needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needed {
    /// GitHub's command line, which `cargo xtask land` asks GitHub through.
    Gh,
}

impl Needed {
    /// Every program that `doctor` holds to a least version.
    pub const ALL: [Self; 1] = [Self::Gh];

    /// Returns the program's name, as the table spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Gh => "gh",
        }
    }

    /// Returns the command of the tool that needs it.
    #[must_use]
    pub const fn needed_by(self) -> &'static str {
        match self {
            Self::Gh => "cargo xtask land",
        }
    }

    /// Returns how to install it at `least` or later, as an instruction.
    #[must_use]
    pub fn install(self, least: &str) -> String {
        match self {
            Self::Gh => format!(
                "Install GitHub's command line, `gh`, at {least} or later, and put it on `PATH`."
            ),
        }
    }
}

/// Holds every needed program to its least version in the manifest at
/// `path` from `root`, whose text is `text`; returns what it found, and a
/// note for each program that is missing.
#[must_use]
pub fn judge(system: &dyn System, root: &Path, path: &str, text: &str) -> (Outcome, Vec<String>) {
    let mut outcome = Outcome::default();
    let mut notes = Vec::new();
    for program in Needed::ALL {
        let name = program.name();
        let Some(least) = least(text, name) else {
            outcome.findings.push(Finding::new(
                LINT,
                path,
                line_of(text, TABLE, None),
                &format!("The program `{name}` has no least version."),
                &format!(
                    "Add `{name} = \"<version>\"` under `{TABLE}` in `{path}`, with the oldest version that `{}` is proved on.",
                    program.needed_by()
                ),
            ));
            continue;
        };
        let invocation = Invocation::new(name, &["--version"], root);
        let failed = |message: &str| {
            Outcome::failed(ToolFailure::new(name, message, &program.install(&least)))
        };
        let output = match system.run(&invocation) {
            Ok(output) => output,
            Err(RunError::NotFound) => {
                notes.push(format!(
                    "`{name}` is not on `PATH`: `{}` needs it at {least} or later, and no other command does.",
                    program.needed_by()
                ));
                continue;
            }
            Err(RunError::Refused(why)) => {
                outcome.absorb(failed(&format!(
                    "The program `{name}` could not start: {why}"
                )));
                continue;
            }
        };
        let found = output
            .succeeded()
            .then(|| version(&output.stdout))
            .flatten();
        let ordered = found.as_deref().and_then(|found| order(found, &least));
        let (Some(found), Some(ordered)) = (found, ordered) else {
            outcome.absorb(failed(&format!(
                "`{}` reported no version that `doctor` can compare. It printed: {}",
                invocation.shown(),
                output.last_words()
            )));
            continue;
        };
        if ordered == Ordering::Less {
            outcome.findings.push(Finding::new(
                LINT,
                path,
                line_of(text, TABLE, Some(name)),
                &format!(
                    "`{}` reports {found}, and `{}` needs {least} at least.",
                    invocation.shown(),
                    program.needed_by()
                ),
                &program.install(&least),
            ));
        }
    }
    (outcome, notes)
}

/// Returns the least version that the manifest's text states for `name`.
fn least(text: &str, name: &str) -> Option<String> {
    let document = DeTable::parse(text).ok()?;
    let mut table = document.get_ref();
    for key in ["package", "metadata", "needs"] {
        let Some(DeValue::Table(inner)) = table.get(key).map(Spanned::get_ref) else {
            return None;
        };
        table = inner;
    }
    match table.get(name).map(Spanned::get_ref) {
        Some(DeValue::String(least)) => Some(least.to_string()),
        Some(_) | None => None,
    }
}

/// Returns how version `found` stands to `least`, number by number, a
/// missing number being 0, and a pre-release, after `-`, below the release
/// of its numbers; `None` when either holds a part that is no number.
#[must_use]
pub fn order(found: &str, least: &str) -> Option<Ordering> {
    let numbers = |version: &str| -> Option<(Vec<u64>, bool)> {
        let (core, pre) = version
            .split_once('-')
            .map_or((version, false), |(core, _)| (core, true));
        let parts = core
            .split('.')
            .map(|part| {
                let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
                digits.then(|| part.parse().ok()).flatten()
            })
            .collect::<Option<Vec<u64>>>()?;
        Some((parts, pre))
    };
    let ((found, early), (least, before)) = (numbers(found)?, numbers(least)?);
    let length = found.len().max(least.len());
    let at = |numbers: &[u64], index: usize| numbers.get(index).copied().unwrap_or(0);
    let by_number = (0..length)
        .map(|index| at(&found, index).cmp(&at(&least, index)))
        .find(|ordered| *ordered != Ordering::Equal)
        .unwrap_or(Ordering::Equal);
    // A release stands above its own pre-release, as a version's number says.
    Some(by_number.then(before.cmp(&early)))
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::order;

    /// Versions are ordered number by number, not as text, and a missing
    /// number is 0.
    ///
    /// Scenario: ten versions are ordered against `2.92.0`, two of them
    /// pre-releases, and two that hold a part that is no number.
    ///
    /// Expected behavior:
    /// - `2.92.0` and `2.92` are equal to it;
    /// - `2.92.1`, `2.100.0` and `3.0.0` are above it, though `2.100.0` is
    ///   below it as text;
    /// - `2.91.99`, `1.200.0` and `2.9.200` are below it;
    /// - `2.92.0-rc1`, a pre-release, is below it, and `2.93.0-rc1` above it;
    /// - `2..0` and `2.x.0` give no order.
    #[test]
    fn versions_are_ordered_number_by_number_and_a_missing_number_is_zero() {
        let least = "2.92.0";
        for (found, ordered) in [
            ("2.92.0", Ordering::Equal),
            ("2.92", Ordering::Equal),
            ("2.92.1", Ordering::Greater),
            ("2.100.0", Ordering::Greater),
            ("3.0.0", Ordering::Greater),
            ("2.91.99", Ordering::Less),
            ("1.200.0", Ordering::Less),
            ("2.9.200", Ordering::Less),
        ] {
            assert_eq!(order(found, least), Some(ordered), "{found}");
        }
        assert_eq!(order("2.92.0-rc1", least), Some(Ordering::Less));
        assert_eq!(order("2.93.0-rc1", least), Some(Ordering::Greater));
        assert_eq!(order("2..0", least), None);
        assert_eq!(order("2.x.0", least), None);
    }
}
