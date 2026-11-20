// SPDX-License-Identifier: MIT OR Apache-2.0
//! One run of the reader: the copies written, ast-grep asked in batches, and
//! each text answered or failed.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::stages::Tool;
use crate::syntax::copy::defused;
use crate::syntax::found::{self, Match};
use crate::system::{Invocation, System};

/// How many bytes of paths one command line holds at most: far below what a
/// system admits in one, so that a change of any size is read, in batches.
pub const LINE: usize = 100_000;

/// Holds one text to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    /// Where its copy is kept, from the folder of the copies.
    pub copy: String,
    /// How a failure names it: its path in backticks, and which text of the
    /// file it is when a file has more than one.
    pub shown: String,
    /// The text, as the tree or the base spells it.
    pub text: String,
}

/// Holds what one part asks of the reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked<'a> {
    /// The part's folder of copies, from the target directory. Its
    /// configuration lies there too.
    pub folder: &'a str,
    /// The rules to run, as [`crate::syntax::set`] joins them.
    pub rules: &'a str,
    /// What of a text cannot be read when ast-grep gives no answer for it,
    /// such as `its tests`.
    pub wanted: &'a str,
}

/// Holds what one run read: for each text, in the order given, its matches,
/// or none when ast-grep gave no answer for it; and the failure of each
/// text with none.
#[derive(Clone, Debug, Default)]
pub struct Scanned {
    /// The matches of each text. A text of white space alone owes no answer
    /// and has no match.
    pub read: Vec<Option<Vec<Match>>>,
    /// The failure of each text that ast-grep passed over.
    pub failures: Vec<ToolFailure>,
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

/// Writes a copy of each of `texts` and returns what ast-grep reads of each.
/// With no text, nothing is written and ast-grep does not run.
///
/// # Errors
///
/// Returns the failure of a copy or of the configuration that cannot be
/// written, or of ast-grep when it does not start or fails as a whole.
pub fn scan(
    context: &Context,
    system: &dyn System,
    asked: &Asked<'_>,
    texts: &[Text],
) -> Result<Scanned, Outcome> {
    if texts.is_empty() {
        return Ok(Scanned::default());
    }
    let folder = context.target.join(asked.folder);
    let written = |path: &PathBuf, text: &str| {
        system.write(path, text).map_err(|why| {
            Outcome::failed(ToolFailure::new(
                "xtask",
                &format!("`{}` cannot be written: {why}", path.display()),
                &format!(
                    "Make `{}` writable, and run `cargo xtask verify` again.",
                    folder.display()
                ),
            ))
        })
    };
    let config = folder.join("sgconfig.yml");
    written(&config, "ruleDirs: []\n")?;
    let mut copies = Vec::new();
    for text in texts {
        let copy = folder.join(&text.copy);
        written(&copy, &defused(&text.text))?;
        copies.push(copy.to_string_lossy().into_owned());
    }
    let mut answered = BTreeMap::new();
    let given: Vec<&str> = copies.iter().map(String::as_str).collect();
    for batch in batches(&given, LINE) {
        let printed = ask(
            context,
            system,
            &config.to_string_lossy(),
            asked.rules,
            batch,
        )?;
        answered.extend(found::read(&printed));
    }
    let mut scanned = Scanned::default();
    for (text, copy) in texts.iter().zip(&copies) {
        let matches = match answered.remove(copy) {
            Some(matches) => Some(matches),
            None if text.text.trim().is_empty() => Some(Vec::new()),
            None => {
                scanned.failures.push(passed_over(text, asked.wanted));
                None
            }
        };
        scanned.read.push(matches);
    }
    Ok(scanned)
}

/// Runs ast-grep with `rules` over one batch of copies, and returns what it
/// printed.
fn ask(
    context: &Context,
    system: &dyn System,
    config: &str,
    rules: &str,
    copies: &[&str],
) -> Result<String, Outcome> {
    let version = context.pin("ast-grep").unwrap_or("its pinned version");
    let tool = Tool::new(
        "ast-grep",
        &format!("Install it with `cargo install --locked ast-grep --version {version}`."),
    );
    let mut args = vec![
        "scan",
        "--config",
        config,
        "--inline-rules",
        rules,
        "--json=stream",
        "--",
    ];
    args.extend_from_slice(copies);
    let invocation = Invocation::new("ast-grep", &args, &context.root);
    let output = tool.launch(system, &invocation)?;
    let judged = tool.judge(&invocation, &output, Vec::new());
    if !judged.failures.is_empty() {
        return Err(judged);
    }
    Ok(output.stdout)
}

/// The failure of ast-grep for a text that it gave no answer for.
fn passed_over(text: &Text, wanted: &str) -> ToolFailure {
    ToolFailure::new(
        "ast-grep",
        &format!(
            "`ast-grep scan` gave no answer for {}, a file of {} bytes, so {wanted} cannot be read.",
            text.shown,
            text.text.len()
        ),
        "Split the file if it is too large for ast-grep, which passes over one of more than some 200,000 lines; else run `ast-grep scan` over it alone to read what stops it.",
    )
}
