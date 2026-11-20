// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `GUIDE-002` reads of the base, from git: the text that a hub held at
//! the commit the change is measured from, so that a hub the change grew is
//! known.

use std::path::Path;

use crate::finding::ToolFailure;
use crate::system::{Invocation, Output, System};

/// Returns the text at commit `from` of each of `paths` that the commit
/// holds, as `(path, text)`; a path the commit does not hold is left out.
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
) -> Result<Vec<(String, String)>, ToolFailure> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec!["ls-tree", "-z", "--name-only", from, "--"];
    args.extend_from_slice(paths);
    let held = git(system, root, &args)?;
    let mut texts = Vec::new();
    for path in held.stdout.split('\0').filter(|path| !path.is_empty()) {
        let shown = git(system, root, &["show", &format!("{from}:./{path}")])?;
        texts.push((path.to_owned(), shown.stdout));
    }
    Ok(texts)
}

/// Runs git at `root` and returns what it printed when it succeeded.
fn git(system: &dyn System, root: &Path, args: &[&str]) -> Result<Output, ToolFailure> {
    let invocation = Invocation::new("git", args, root);
    let failed = |said: String| {
        let command = args.first().copied().unwrap_or_default();
        ToolFailure::new(
            "git",
            &format!(
                "`git {command}` failed while the hubs at the base were read, so no hub was held to the 2% that a grown hub keeps free.{said}"
            ),
            &format!(
                "Run `{}` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`.",
                invocation.short()
            ),
        )
    };
    let output = system.run(&invocation).map_err(|_| failed(String::new()))?;
    if output.succeeded() {
        return Ok(output);
    }
    // git ends a failure with a hint on its usage; its reason is the line
    // that opens with `fatal:`.
    let said = output
        .stderr
        .lines()
        .find(|line| line.starts_with("fatal:"))
        .map_or_else(|| output.last_words(), str::to_owned);
    Err(failed(format!(" It printed: {said}")))
}
