// SPDX-License-Identifier: MIT OR Apache-2.0
//! A run of `cargo xtask drift`: the two files read and compared, and what
//! the run met written to its summary.

use std::path::{Path, PathBuf};

use crate::finding::{Outcome, ToolFailure};
use crate::system::System;

use super::{expected, findings, rules, said};

/// Holds where the comparison reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The expectation, a file of the repository.
    pub expected: PathBuf,
    /// GitHub's answer, as it was written to a file.
    pub answer: PathBuf,
    /// The run's summary, where the service gives one.
    pub summary: Option<PathBuf>,
}

/// The failure of `xtask` for a file that the comparison cannot read.
fn unread(path: &Path, whose: &str, why: &str) -> ToolFailure {
    ToolFailure::new(
        "xtask",
        &format!(
            "The file `{}`, {whose}, cannot be read. {why}",
            path.display()
        ),
        "Give `--expected` the repository's expectation and `--answer` what GitHub answered for the branch's rules, unchanged.",
    )
}

/// Compares the answer with the expectation, and returns what the run says
/// when they agree. Where a summary is given, the sentence is written to it
/// too, and under it each finding, with its fix.
///
/// # Errors
///
/// Returns the outcome to print instead: the findings, or the failure that
/// stopped the comparison.
pub fn judge(system: &dyn System, files: &Files) -> Result<String, Outcome> {
    let read = |path: &Path, whose: &str| {
        system
            .read(path)
            .map_err(|why| Outcome::failed(unread(path, whose, &format!("{why}."))))
    };
    let path = files.expected.to_string_lossy().replace('\\', "/");
    let stated = read(&files.expected, "the expectation")?;
    let stated = expected(&stated)
        .map_err(|why| Outcome::failed(unread(&files.expected, "the expectation", &why)))?;
    let answered = read(&files.answer, "GitHub's answer")?;
    let answered = rules(&answered)
        .map_err(|why| Outcome::failed(unread(&files.answer, "GitHub's answer", &why)))?;
    let found = findings(&path, &stated, &answered);
    let sentence = said(&path, &stated, answered.len(), found.len());
    if let Some(summary) = &files.summary {
        let already = system.read(summary).unwrap_or_default();
        let mut lines = vec![sentence.clone()];
        lines.extend(found.iter().map(|finding| format!("- {finding}")));
        system
            .write(summary, &format!("{already}{}\n", lines.join("\n")))
            .map_err(|why| {
                Outcome::failed(ToolFailure::new(
                    "xtask",
                    &format!(
                        "The run's summary, `{}`, cannot be written: {why}",
                        summary.display()
                    ),
                    "Give `--summary` the file that the service names for the step's summary, or leave it out.",
                ))
            })?;
    }
    if found.is_empty() {
        Ok(sentence)
    } else {
        Err(Outcome::found(found))
    }
}
