// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the test functions of Python and of Rust files with ast-grep, the
//! tree's reader of syntax.
//!
//! ast-grep never reads a file of the tree. It reads a copy of each text,
//! kept under cargo's target directory, in which the words that tell
//! ast-grep to disregard its matches are spelt otherwise, at the same length,
//! so that no comment of a file hides a test. It is given a configuration of
//! the tool's own, so it reads none of the project's, and the copies follow
//! `--`, so no name reads as an option. Every copy given must be answered:
//! `python-file` and `rust-file` match once in a file with text, and a copy
//! with no answer was passed over, which is ast-grep's failure, never "no
//! tests".
//!
//! - **A Python test function** is a function whose name opens with `test`,
//!   at the top of its file or in a class, and in no other function. Its name
//!   is pytest's without parameters: the classes around it and its own name,
//!   joined with `::`. A name defined twice in one place is one test, at its
//!   last line.
//! - **A Rust test** is a function under an attribute `#[test]` or
//!   `#[<path>::test]`. Its name is the `mod`s around it and its own name,
//!   joined with `::`.
//!
//! **What a reader of syntax does not see:** which classes pytest collects,
//! since that follows a class's name, what it inherits and its `__init__`, so
//! a test function in a class that only other classes inherit is one test
//! function here, named after the class that defines it; a function that an
//! assignment or a decorator makes; a test that a macro writes; and a
//! project's own setting of which files and names hold tests.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::stages::Tool;
use crate::system::{Invocation, System};

/// The folder under the target directory that holds the copies of the texts
/// and the configuration.
pub const FOLDER: &str = "xtask/upstream";

/// The words in a comment that tell ast-grep to disregard its matches.
const DISREGARD: &str = "ast-grep-ignore";

/// The same words, spelt so that ast-grep does not know them.
const DEFUSED: &str = "ast-grep-ign0re";

/// How many copies one run of ast-grep is given, so that a command line
/// stays far below what a system admits.
const BATCH: usize = 100;

/// The rules that ast-grep runs, each `<language>-<fact>`. `python-file` and
/// `rust-file` match once in every file with text, so that a file with no
/// answer is known to have been passed over.
pub const RULES: &str = r"id: python-file
language: Python
rule:
  kind: module
---
id: python-def
language: Python
rule:
  kind: function_definition
  has:
    field: name
    pattern: $NAME
---
id: python-class
language: Python
rule:
  kind: class_definition
  has:
    field: name
    pattern: $NAME
---
id: rust-file
language: Rust
rule:
  kind: source_file
---
id: rust-test
language: Rust
rule:
  kind: function_item
  has:
    field: name
    pattern: $NAME
  follows:
    stopBy:
      not:
        any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
    kind: attribute_item
    regex: ^#\[([A-Za-z0-9_]+::)*test(\((?s:.*)\))?\]$
---
id: rust-scope
language: Rust
rule:
  kind: mod_item
  has:
    field: body
    kind: declaration_list
  all:
    - has:
        field: name
        pattern: $NAME
";

/// Holds one test function of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Test {
    /// Its name in its file: what is around it and its own name, joined
    /// with `::`.
    pub name: String,
    /// The line of its definition, counted from 1.
    pub line: u32,
}

/// Returns whether ast-grep reads tests in the file at `path`: a Python or a
/// Rust file, by its name.
#[must_use]
pub fn reads(path: &str) -> bool {
    let extension = Path::new(path).extension().and_then(|name| name.to_str());
    matches!(extension, Some("py" | "rs"))
}

/// Returns `text` as ast-grep is given it: the words that tell it to
/// disregard its matches spelt otherwise, at the same length.
#[must_use]
pub fn defused(text: &str) -> String {
    text.replace(DISREGARD, DEFUSED)
}

/// Returns the tests of each of `paths`, files of the repository named from
/// its root, by path. A file that cannot be read as text is left out of the
/// answer; a file with no text holds no test.
///
/// # Errors
///
/// Returns the failure of a copy that cannot be written, or of ast-grep.
pub fn tests_of(
    context: &Context,
    system: &dyn System,
    paths: &[String],
) -> Result<BTreeMap<String, Vec<Test>>, Outcome> {
    let folder = context.target.join(FOLDER);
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
    let mut found = BTreeMap::new();
    let mut copies: Vec<(String, String)> = Vec::new();
    for path in paths {
        let Ok(text) = system.read(&context.root.join(path)) else {
            continue;
        };
        if text.trim().is_empty() {
            found.insert(path.clone(), Vec::new());
            continue;
        }
        let copy = folder.join(path);
        written(&copy, &defused(&text))?;
        copies.push((path.clone(), copy.to_string_lossy().into_owned()));
    }
    if copies.is_empty() {
        return Ok(found);
    }
    let config = folder.join("sgconfig.yml");
    written(&config, "ruleDirs: []\n")?;
    let mut answered = BTreeMap::new();
    for batch in copies.chunks(BATCH) {
        let given: Vec<&str> = batch.iter().map(|(_, copy)| copy.as_str()).collect();
        answered.extend(ask(context, system, &config.to_string_lossy(), &given)?);
    }
    for (path, copy) in copies {
        match answered.remove(&copy) {
            Some(tests) => found.insert(path, tests),
            None => return Err(Outcome::failed(passed_over(&path))),
        };
    }
    Ok(found)
}

/// Runs ast-grep with [`RULES`] over one batch of copies.
fn ask(
    context: &Context,
    system: &dyn System,
    config: &str,
    copies: &[&str],
) -> Result<BTreeMap<String, Vec<Test>>, Outcome> {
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
        RULES,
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
    Ok(read(&output.stdout))
}

/// The failure of ast-grep for a file that it gave no answer for.
fn passed_over(path: &str) -> ToolFailure {
    ToolFailure::new(
        "ast-grep",
        &format!("`ast-grep scan` gave no answer for `{path}`, so its tests cannot be read."),
        "Run `ast-grep scan` over the file alone to read what stops it; ast-grep passes over a file that is too large for it.",
    )
}

/// One match of a rule.
#[derive(Clone, Debug)]
struct Match {
    rule: String,
    start: u64,
    end: u64,
    line: u32,
    name: String,
}

impl Match {
    /// Whether this match is a class, a function or a `mod` that holds
    /// `inner` and is not `inner` itself.
    fn holds(&self, inner: &Self) -> bool {
        matches!(
            self.rule.as_str(),
            "python-def" | "python-class" | "rust-scope"
        ) && self.start <= inner.start
            && inner.end <= self.end
            && (self.start, self.end) != (inner.start, inner.end)
    }
}

/// Returns the tests of each file that `ast-grep scan --json=stream` answered
/// for, by the file as ast-grep printed it. A file that is not here was not
/// read: none of its text matched `python-file` or `rust-file`.
#[must_use]
pub fn read(stdout: &str) -> BTreeMap<String, Vec<Test>> {
    let mut files: BTreeMap<String, Vec<Match>> = BTreeMap::new();
    for found in stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        if let Some((file, found)) = matched(&found) {
            files.entry(file).or_default().push(found);
        }
    }
    files
        .into_iter()
        .filter(|(_, matches)| matches.iter().any(|found| found.rule.ends_with("-file")))
        .map(|(file, matches)| (file, of_file(&matches)))
        .collect()
}

/// Reads one match, with the file it is in.
fn matched(found: &Value) -> Option<(String, Match)> {
    let at = |path: &[&str]| path.iter().try_fold(found, |value, key| value.get(key));
    let text = |path: &[&str]| at(path).and_then(Value::as_str).map(str::to_owned);
    let number = |path: &[&str]| at(path).and_then(Value::as_u64);
    let line = number(&["range", "start", "line"])?;
    Some((
        text(&["file"])?,
        Match {
            rule: text(&["ruleId"])?,
            start: number(&["range", "byteOffset", "start"])?,
            end: number(&["range", "byteOffset", "end"])?,
            // ast-grep counts lines from 0.
            line: u32::try_from(line + 1).unwrap_or(u32::MAX),
            name: text(&["metaVariables", "single", "NAME", "text"]).unwrap_or_default(),
        },
    ))
}

/// The tests of one file, from its matches, in the order of their lines.
fn of_file(matches: &[Match]) -> Vec<Test> {
    let mut lines: BTreeMap<String, u32> = BTreeMap::new();
    for found in matches {
        let test = match found.rule.as_str() {
            "python-def" => found.name.starts_with("test"),
            "rust-test" => true,
            _ => false,
        };
        if !test {
            continue;
        }
        let mut around: Vec<&Match> = matches.iter().filter(|outer| outer.holds(found)).collect();
        if around.iter().any(|outer| outer.rule == "python-def") {
            continue;
        }
        around.sort_by_key(|outer| outer.start);
        let mut names: Vec<&str> = around.iter().map(|outer| outer.name.as_str()).collect();
        names.push(&found.name);
        let line = lines.entry(names.join("::")).or_insert(found.line);
        *line = (*line).max(found.line);
    }
    let mut tests: Vec<Test> = lines
        .into_iter()
        .map(|(name, line)| Test { name, line })
        .collect();
    tests.sort_by(|left, right| (left.line, &left.name).cmp(&(right.line, &right.name)));
    tests
}

#[cfg(test)]
mod tests;
