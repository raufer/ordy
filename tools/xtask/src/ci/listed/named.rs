// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which lost test a `Test-Change` trailer names, and whether it admits it.
//!
//! A trailer's value opens with `<path>::<test>` and goes on with a reason.
//!
//! `<test>` is an end of the test's whole name, from a `::` on. The whole
//! name is the test's binary and then its full name, as in
//! `xtask::verify::ci::plan::a_job_is_due`, so that two tests of one name in
//! two binaries can be told apart. A trailer names a lost test only when no
//! other test that the base runs in the same crate ends so: one whose
//! `<test>` more than one of them ends with names none of them, and the
//! finding asks for more of the name. Two tests of one crate with one whole
//! name, which no end tells apart, count as one.
//!
//! `<path>` is a file that the base's tree holds under the crate's folder,
//! read from git, with no part that climbs. The runner gives no file, so the
//! path is held to be a file of the crate at the base, and not to be the
//! test's own.

use std::collections::BTreeSet;
use std::path::Path;

use crate::base;
use crate::finding::ToolFailure;
use crate::known::branch::{self, Named, Spelling, TEST_CHANGE, Trailer};
use crate::system::System;

use super::Lost;

/// What this file reads from git, as a failure of git names it.
const READING: &str = "the files that the trailers name";

/// Holds what a trailer is held to, which is the base's own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Every test that the base runs: its crate's folder, from the root of
    /// the base's checkout, and its whole name.
    pub ran: Vec<(String, String)>,
    /// Each path that a trailer gives and that is a file of the base's tree.
    pub files: BTreeSet<String>,
}

/// Names how the trailers of the branch answer for a lost test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answered {
    /// One names it alone, by a file of the base, and gives a reason.
    Admitted,
    /// One names it alone, by a file of the base, and gives no reason.
    NoReason,
    /// One names it alone, by this path, which is no file that the base
    /// holds under the test's crate.
    NoFile(String),
    /// One gives this end of its name, which this many tests that the base
    /// runs in its crate end with.
    Shared {
        /// The end of a name that the trailer gives.
        given: String,
        /// How many tests of the crate end with it.
        ends: usize,
    },
    /// None names it.
    Unnamed,
}

/// Returns the whole name of a test: its binary, then its full name.
#[must_use]
pub fn whole(binary: &str, name: &str) -> String {
    format!("{binary}::{name}")
}

/// Returns whether the whole name `whole` is `given`, or ends with it from a
/// `::` on.
fn ends(whole: &str, given: &str) -> bool {
    whole == given
        || whole
            .strip_suffix(given)
            .is_some_and(|rest| rest.ends_with("::"))
}

/// Returns what a `Test-Change` trailer gives: the first word of its value,
/// its path and its end of a name.
fn given(trailer: &Trailer) -> Option<(&str, &str, &str)> {
    let named = trailer
        .value
        .split_whitespace()
        .next()
        .filter(|_| trailer.is(TEST_CHANGE))?;
    let (path, test) = named.split_once("::")?;
    Some((named, path, test))
}

/// Returns whether `path` is written as a path from the repository's root
/// that climbs nowhere: no part of it is empty, `.` or `..`.
fn plain(path: &str) -> bool {
    path.split('/')
        .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Returns whether `path` lies under `folder`, a crate's folder from the
/// root; every path lies under the crate at the root.
fn under(folder: &str, path: &str) -> bool {
    folder.is_empty()
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Returns each path that a `Test-Change` trailer of `trailers` gives and
/// that is a file at the commit `from`, read from git. A path that is not
/// plain is never asked of git, and is no file.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot read the commit.
pub fn files(
    system: &dyn System,
    root: &Path,
    from: &str,
    trailers: &[Trailer],
) -> Result<BTreeSet<String>, ToolFailure> {
    let paths: BTreeSet<&str> = trailers
        .iter()
        .filter_map(given)
        .map(|(_, path, _)| path)
        .filter(|path| plain(path))
        .collect();
    let paths: Vec<&str> = paths.into_iter().collect();
    Ok(base::files(system, root, from, &paths, READING)?
        .into_iter()
        .collect())
}

/// Returns how the trailers of `trailers` answer for `lost`, held to what
/// the base holds: admitted when one names it alone, by a file of the base
/// under its crate, with a reason; else what the nearest of them lacks.
#[must_use]
pub fn answered(trailers: &[Trailer], lost: &Lost, held: &Held) -> Answered {
    let this = whole(&lost.binary, &lost.name);
    let mut said = Vec::new();
    let (mut no_file, mut shared) = (None, None);
    for trailer in trailers {
        let Some((named, path, test)) = given(trailer) else {
            continue;
        };
        if !ends(&this, test) {
            continue;
        }
        let so: BTreeSet<&str> = held
            .ran
            .iter()
            .filter(|(folder, other)| *folder == lost.folder && ends(other, test))
            .map(|(_, other)| other.as_str())
            .collect();
        if so.len() > 1 {
            shared.get_or_insert(Answered::Shared {
                given: test.to_owned(),
                ends: so.len(),
            });
        } else if under(&lost.folder, path) && held.files.contains(path) {
            said.push(trailer.names(TEST_CHANGE, named, Spelling::Flat));
        } else {
            no_file.get_or_insert(Answered::NoFile(path.to_owned()));
        }
    }
    match branch::strongest(&said) {
        Named::WithReason => Answered::Admitted,
        Named::WithoutReason => Answered::NoReason,
        Named::No => no_file.or(shared).unwrap_or(Answered::Unnamed),
    }
}

#[cfg(test)]
mod tests;
