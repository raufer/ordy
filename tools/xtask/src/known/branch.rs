// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `KNOWN-001` and `TEST-016` read of the branch, from git: the trailers
//! of its commits, read by git's own parser, and a file's text at the base.
//!
//! The branch is the commits from the commit that the changed set is measured
//! from to `HEAD`: the base that `verify` already uses.
//!
//! A trailer names an entry or a test when its value opens with that name
//! and goes on with a reason; the place that a fix leaves for the reason,
//! `<reason>`, is none. An entry's name is compared as it is spelt
//! ([`Spelling::Exact`]): it holds no run of spaces, so a finding prints it
//! whole, and one trailer names one entry. A test's name is its path and its
//! name in the file, and runs of white space in it count as one
//! ([`Spelling::Flat`]), as a finding's fix prints them.

use std::path::Path;

use crate::changed::git;
use crate::finding::ToolFailure;
use crate::system::System;

/// The trailer that admits an entry of the list.
pub const KNOWN_FINDING: &str = "Known-Finding";

/// The trailer that answers for a test that is removed, skipped or loosened.
pub const TEST_CHANGE: &str = "Test-Change";

/// What this file reads from git, as a failure of git names it.
const READING: &str = "the branch";

/// What a fix writes where the reason goes, which is no reason.
const PLACEHOLDER: &str = "<reason>";

/// How many bytes of paths one command line holds at most: far below what a
/// system admits in one, so that a change of any size is read, in batches.
pub const LINE: usize = 100_000;

/// Holds one trailer of a commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trailer {
    /// Its key, as the commit spells it.
    pub key: String,
    /// Its value, its folded lines joined.
    pub value: String,
}

/// Names whether a trailer names something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// Its value does not open with the name.
    No,
    /// Its value is the name and nothing after it: it gives no reason.
    WithoutReason,
    /// Its value is the name and then a reason.
    WithReason,
}

/// Names how a name is compared with a trailer's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spelling {
    /// Byte for byte.
    Exact,
    /// With each run of white space as one space.
    Flat,
}

impl Trailer {
    /// Returns whether this trailer is a `key` trailer; git's own matching of
    /// keys ignores case.
    #[must_use]
    pub fn is(&self, key: &str) -> bool {
        self.key.eq_ignore_ascii_case(key)
    }

    /// Returns whether this trailer is a `key` trailer whose value names
    /// `name`: the name, then white space, then the reason.
    #[must_use]
    pub fn names(&self, key: &str, name: &str, spelling: Spelling) -> Named {
        if !self.is(key) {
            return Named::No;
        }
        let rest = match spelling {
            Spelling::Exact => self.value.strip_prefix(name).map(str::to_owned),
            Spelling::Flat => flat(&self.value)
                .strip_prefix(&flat(name))
                .map(str::to_owned),
        };
        match rest.as_deref() {
            None => Named::No,
            Some("") => Named::WithoutReason,
            Some(rest) if !rest.starts_with(char::is_whitespace) => Named::No,
            Some(rest) if rest.trim().is_empty() || rest.trim() == PLACEHOLDER => {
                Named::WithoutReason
            }
            Some(_) => Named::WithReason,
        }
    }
}

/// Returns how the trailers of `trailers` name `name` under `key`: with a
/// reason when one does, else without one when one does, else not at all.
#[must_use]
pub fn named(trailers: &[Trailer], key: &str, name: &str, spelling: Spelling) -> Named {
    let found: Vec<Named> = trailers
        .iter()
        .map(|trailer| trailer.names(key, name, spelling))
        .collect();
    if found.contains(&Named::WithReason) {
        Named::WithReason
    } else if found.contains(&Named::WithoutReason) {
        Named::WithoutReason
    } else {
        Named::No
    }
}

/// `text` with each run of white space as one space, and none at its ends.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Returns the `Known-Finding` and `Test-Change` trailers of the commits in
/// `from..HEAD`, the latest commit first.
///
/// # Errors
///
/// Returns a failure of `git` when `git log` cannot run or fails.
pub fn trailers(system: &dyn System, root: &Path, from: &str) -> Result<Vec<Trailer>, ToolFailure> {
    let format = format!("--format=%(trailers:key={KNOWN_FINDING},key={TEST_CHANGE},unfold)");
    let range = format!("{from}..HEAD");
    let output = git(system, root, &["log", &format, &range], READING)?;
    Ok(read_trailers(&output.stdout))
}

/// Reads what `git log --format=%(trailers:…)` printed: one `Key: value`
/// line for each trailer.
#[must_use]
pub fn read_trailers(text: &str) -> Vec<Trailer> {
    text.lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| Trailer {
            key: key.trim().to_owned(),
            value: value.trim().to_owned(),
        })
        .filter(|trailer| !trailer.key.is_empty())
        .collect()
}

/// Returns `paths` in runs that each hold at most `allowance` bytes, a path
/// alone when it is longer, in their order.
#[must_use]
pub fn batches<'a>(paths: &'a [&'a str], allowance: usize) -> Vec<&'a [&'a str]> {
    let mut found = Vec::new();
    let (mut start, mut held) = (0, 0);
    for (at, path) in paths.iter().enumerate() {
        if at > start && held + path.len() + 1 > allowance {
            found.extend(paths.get(start..at));
            (start, held) = (at, 0);
        }
        held += path.len() + 1;
    }
    found.extend(paths.get(start..).filter(|rest| !rest.is_empty()));
    found
}

/// Returns the text at `from` of each of `paths` that the commit holds, as
/// `(path, text)`; a path the commit does not hold is left out.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot read the commit, as in a
/// shallow history that does not reach it.
pub fn at_base(
    system: &dyn System,
    root: &Path,
    from: &str,
    paths: &[&str],
) -> Result<Vec<(String, String)>, ToolFailure> {
    let mut texts = Vec::new();
    for batch in batches(paths, LINE) {
        let mut args = vec!["ls-tree", "-z", "--name-only", from, "--"];
        args.extend_from_slice(batch);
        let held = git(system, root, &args, READING)?;
        for path in held.stdout.split('\0').filter(|path| !path.is_empty()) {
            let shown = git(
                system,
                root,
                &["show", &format!("{from}:./{path}")],
                READING,
            )?;
            texts.push((path.to_owned(), shown.stdout));
        }
    }
    Ok(texts)
}

#[cfg(test)]
mod tests;
