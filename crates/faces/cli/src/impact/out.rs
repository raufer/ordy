// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `--out` writes: the decision's record and the list of tests to run, in the folder that it names, and never an older list where it cannot write them (1.6 of `docs/spec/impact.md`).

use std::fs;
use std::io::{Error, ErrorKind};
use std::path::Path;

use ::run::Written;

/// The file that holds the decision's record.
const DECISION: &str = "decision.json";

/// The file that holds the tests to run.
const TESTS: &str = "tests.txt";

/// Writes `written` in the folder at `folder`, made where none stands: it
/// first takes away the list of tests that an earlier run left there, then
/// writes the decision's record and the list, each to a file beside it that
/// is then moved into its place, so that a list stands there only whole and
/// only of this answer.
///
/// # Errors
///
/// What the system said of the first step that failed.
pub(super) fn write(folder: &Path, written: &Written) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    match fs::remove_file(folder.join(TESTS)) {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.to_string()),
        Ok(()) | Err(_) => {}
    }
    placed(folder, DECISION, &written.decision)?;
    placed(folder, TESTS, &written.tests)
}

/// Writes `text` to the file `name` of `folder`, by a file beside it that is
/// moved into its place, and takes that file away where a step fails.
///
/// # Errors
///
/// What the system said of the step that failed.
fn placed(folder: &Path, name: &str, text: &str) -> Result<(), String> {
    let partial = folder.join(format!(".{name}.partial"));
    let moved = fs::write(&partial, text).and_then(|()| fs::rename(&partial, folder.join(name)));
    moved.map_err(|error: Error| {
        let _ = fs::remove_file(&partial);
        error.to_string()
    })
}
