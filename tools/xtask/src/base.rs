// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a part of the tool reads of the base, from git: the text that a file
//! held at the commit that the change is measured from.
//!
//! The paths are asked of git in runs that one command line holds
//! ([`batches`]), so that a change of any size is read.

use std::path::Path;

use crate::changed::git;
use crate::finding::ToolFailure;
use crate::system::System;

/// How many bytes of paths one command line holds at most: far below what a
/// system admits in one, so that a change of any size is read, in batches.
pub const LINE: usize = 100_000;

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
/// `(path, text)`; a path the commit does not hold is left out, and git is
/// asked for the text of none. `reading` says what was being read, for a
/// failure's text.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot read the commit, as in a
/// shallow history that does not reach it.
pub fn texts(
    system: &dyn System,
    root: &Path,
    from: &str,
    paths: &[&str],
    reading: &str,
) -> Result<Vec<(String, String)>, ToolFailure> {
    let mut texts = Vec::new();
    for batch in batches(paths, LINE) {
        let mut args = vec!["ls-tree", "-z", "--name-only", from, "--"];
        args.extend_from_slice(batch);
        let held = git(system, root, &args, reading)?;
        for path in held.stdout.split('\0').filter(|path| !path.is_empty()) {
            let shown = git(
                system,
                root,
                &["show", &format!("{from}:./{path}")],
                reading,
            )?;
            texts.push((path.to_owned(), shown.stdout));
        }
    }
    Ok(texts)
}

/// Returns each of `paths` that is a file at the commit `from`, as git
/// spells it; a path that the commit does not hold, or holds as a folder, is
/// left out. `reading` says what was being read, for a failure's text.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot read the commit, as in a
/// shallow history that does not reach it.
pub fn files(
    system: &dyn System,
    root: &Path,
    from: &str,
    paths: &[&str],
    reading: &str,
) -> Result<Vec<String>, ToolFailure> {
    let mut files = Vec::new();
    for batch in batches(paths, LINE) {
        let mut args = vec!["ls-tree", "-z", from, "--"];
        args.extend_from_slice(batch);
        let held = git(system, root, &args, reading)?;
        // Each entry is `<mode> <type> <object>`, a tab, and the path.
        for entry in held.stdout.split('\0') {
            if let Some((kind, path)) = entry.split_once('\t')
                && kind.split(' ').nth(1) == Some("blob")
            {
                files.push(path.to_owned());
            }
        }
    }
    Ok(files)
}
