// SPDX-License-Identifier: MIT OR Apache-2.0
//! Measures how fast the parser reads Python: a tree of files, or the files
//! a caller names, under the grammar of Python 3.15.
//!
//! `parse <folder> [--passes <n>] [--faults]` finds every `.py` and `.pyi`
//! file under `folder`, leaving out each folder whose name opens with `.`
//! and every `__pycache__`, and prints one line for each measure, a name
//! and its value apart by a tab: what the files are and how many the
//! grammar admits, then the times of each way of reading them ([`tree`]),
//! then each distinct message with its count. `--faults` adds a line for
//! each place that the grammar refuses, with its file and its line.
//!
//! `parse --named <file>...` reads each file named once and prints its
//! answer, so that a run of the program, timed from outside, is the floor of
//! an answer for the files a caller names: the process, its start, and the
//! reading of those files.
//!
//! A command line that it does not take, or a file or folder that it cannot
//! read, is one line on standard error and exit 2.

mod measure;
mod tree;

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use importa_parse_ruff::{Kind, Python, Syntax, read};

/// The version whose grammar every file is read under.
const PYTHON: Python = Python::new(3, 15);

/// What the command line asks for.
enum Asked {
    /// Measure the tree under a folder.
    Tree {
        /// The folder.
        folder: PathBuf,
        /// How many times each warm way of reading is run; the best is kept.
        passes: usize,
        /// Whether each place that the grammar refuses gets its own line.
        faults: Faults,
    },
    /// Read the files named, once.
    Named(Vec<PathBuf>),
}

/// Whether the report names each place that the grammar refuses.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Faults {
    /// One line for each place.
    Listed,
    /// The counts alone.
    Counted,
}

/// Returns what `words`, the command line after the program's name, asks
/// for, or the sentence that says why it is not taken.
fn asked(words: &[String]) -> Result<Asked, String> {
    let usage = "Give a folder, with `--passes <n>` and `--faults` if wanted, or `--named` and the files to read.";
    let mut words = words.iter();
    let Some(first) = words.next() else {
        return Err(usage.to_owned());
    };
    if first == "--named" {
        let named: Vec<PathBuf> = words.map(PathBuf::from).collect();
        return if named.is_empty() {
            Err(usage.to_owned())
        } else {
            Ok(Asked::Named(named))
        };
    }
    let mut passes = 3;
    let mut faults = Faults::Counted;
    while let Some(word) = words.next() {
        match word.as_str() {
            "--faults" => faults = Faults::Listed,
            "--passes" => {
                passes = words
                    .next()
                    .and_then(|count| count.parse().ok())
                    .filter(|count| *count > 0)
                    .ok_or_else(|| "`--passes` takes a whole number above 0.".to_owned())?;
            }
            other => {
                return Err(format!(
                    "The word `{other}` is not one that the benchmark takes. {usage}"
                ));
            }
        }
    }
    Ok(Asked::Tree {
        folder: PathBuf::from(first),
        passes,
        faults,
    })
}

/// Returns the name that the report gives a kind of place, in the words of
/// the crate's hub.
fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Error => "syntax-error",
        Kind::Unsupported => "unsupported-syntax",
    }
}

/// Returns the report on the files named: one line for each, its path and
/// its answer, and one more for each place that the grammar refuses.
fn named(paths: &[PathBuf]) -> Result<String, String> {
    let mut report = String::new();
    for path in paths {
        let bytes = std::fs::read(path)
            .map_err(|error| format!("The file `{}` cannot be read: {error}.", path.display()))?;
        let syntax = read(&bytes, PYTHON);
        let answer = match &syntax {
            Syntax::Valid => "valid".to_owned(),
            Syntax::NotUtf8 { offset } => format!("not-utf8\t{offset}"),
            Syntax::Invalid(errors) => format!("invalid\t{}", errors.len()),
        };
        let _ = writeln!(report, "{}\t{answer}", path.display());
        if let Syntax::Invalid(errors) = syntax {
            for error in errors {
                let _ = writeln!(
                    report,
                    "\t{}\t{}\t{}",
                    error.line,
                    kind(error.kind),
                    error.message
                );
            }
        }
    }
    Ok(report)
}

/// Writes `text` to standard output, the benchmark's one output.
#[expect(
    clippy::disallowed_methods,
    reason = "a benchmark's report is the program's one output, and `main` writes it here"
)]
fn print(text: &str) -> std::io::Result<()> {
    std::io::stdout().lock().write_all(text.as_bytes())
}

/// Writes `text` to standard error, as the one line of a command line or a
/// file that the benchmark cannot take.
#[expect(
    clippy::disallowed_methods,
    reason = "a benchmark that cannot run says why on standard error, from `main`"
)]
fn complain(text: &str) {
    let _ = writeln!(std::io::stderr().lock(), "{text}");
}

/// Runs the benchmark that the command line asks for.
fn main() -> ExitCode {
    // Cargo hands a benchmark `--bench` after the words it is given.
    let words: Vec<String> = std::env::args()
        .skip(1)
        .filter(|word| word != "--bench")
        .collect();
    let report = asked(&words).and_then(|asked| match asked {
        Asked::Tree {
            folder,
            passes,
            faults,
        } => tree::report(&folder, passes, faults),
        Asked::Named(paths) => named(&paths),
    });
    match report.map(|text| print(&text)) {
        Ok(Ok(())) => ExitCode::SUCCESS,
        Ok(Err(error)) => {
            complain(&format!("The report could not be written: {error}."));
            ExitCode::from(2)
        }
        Err(why) => {
            complain(&why);
            ExitCode::from(2)
        }
    }
}
