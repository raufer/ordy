// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case's second layer: its tree, its command lines with the words that each hands to the program, its answers, and the sections of the pages that the answers wait for; and each command line run under bash and under zsh.
//!
//! The layer is a table of `waits_for` (each item a page of `docs/spec/`
//! and the number of a section or a statement of it, as `graph.md 2.6`),
//! `tree` (each key a file's path, each value its text), where the lines
//! run in a history, `history`, a table of `remote` and `branch`, the
//! names of a remote and of its default branch, and `commit`, the files
//! of the one commit that `HEAD` and that branch name, as `tree` gives
//! them, and `commands`, each a table of `line`, `words`, `exit` and
//! `answer`. The answers are read and not judged here: where the layer
//! waits for a section, no page states them yet, and where it waits for
//! none, no answer is a sketch, and a test of the program runs the lines.
//! A line is one call of `ordy`
//! that a terminal reads as the shells' `-c` does, so it holds none of
//! [`MORE_THAN_ONE`], no `#`, `{` or `}` outside quotes, no `!` outside
//! single quotes, and no `\` at its end. Each line is run under each shell of
//! [`SHELLS`], in an empty folder, with `ordy` a function that hands its
//! words to the stand-in program `words`; both shells must hand exactly the
//! words that the case states, exit `0` and write nothing to standard error.
//! So an unquoted pattern or parenthesis, which a shell reads as its own, is
//! a failure at its line.

use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, Stdio};

use replay::cases::{Block, json};
use toml::de::DeTable;

use crate::first::At;
use crate::first::fields::{Fields, Value, list, number, table, text, texts};

/// The shells that each line is run under, each with the words that start
/// it with no file of its own settings and run the script that follows.
pub(crate) const SHELLS: [(&str, &[&str]); 2] = [
    ("bash", &["--noprofile", "--norc", "-c"]),
    ("zsh", &["-f", "-c"]),
];

/// The characters that end a command or start another program's work, which
/// no line of a case holds, in quotes or out, so that each line is one call
/// of `ordy`.
pub(crate) const MORE_THAN_ONE: [char; 8] = ['\n', ';', '|', '&', '`', '$', '<', '>'];

/// One command line of a case, the words that it hands to the program, and
/// the line of the case that gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    /// The line, as a person or an agent types it.
    pub(crate) typed: String,
    /// The words that the line hands to `ordy`.
    pub(crate) words: Vec<String>,
    /// The line of the case that gives it.
    pub(crate) at: usize,
}

/// A section or a statement of a page that a second layer waits for, as the
/// layer names it, and the line of the case that names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cited {
    /// The page and the number, as `graph.md 2.6`.
    pub(crate) named: String,
    /// The line of the case that names it.
    pub(crate) at: usize,
}

/// Returns what the second layer `block` of the case at `case` waits for,
/// and its command lines; or the layer's first fault.
pub(crate) fn second_layer(case: &str, block: &Block) -> Result<(Vec<Cited>, Vec<Line>), String> {
    let at = At {
        case,
        text: &block.text,
        line: block.line,
    };
    let document = DeTable::parse(at.text).map_err(|error| {
        let start = error.span().map_or(0, |span| span.start);
        at.fault(
            start,
            &format!(
                "The block is no TOML that can be read: {}",
                error.message().trim()
            ),
        )
    })?;
    let mut fields = Fields::new(at, document.get_ref(), 0);
    let mut waits = Vec::new();
    for item in list(at, fields.required("waits_for")?)? {
        waits.push(Cited {
            named: text(at, item)?,
            at: at.line(item.span().start),
        });
    }
    for (_, file) in table(at, fields.required("tree")?)? {
        text(at, file)?;
    }
    if let Some(history) = fields.optional("history") {
        history_of(at, history)?;
    }
    let mut lines = Vec::new();
    for item in list(at, fields.required("commands")?)? {
        let stated = if waits.is_empty() {
            Answers::Stated
        } else {
            Answers::Awaited
        };
        lines.push(command(at, item, stated)?);
    }
    fields.done()?;
    if lines.is_empty() {
        return Err(at.fault(0, "The second layer gives no command line."));
    }
    Ok((waits, lines))
}

/// Reads the history of the table `value`: the names of a remote and of its default branch, and the files of its one commit, each a text.
fn history_of(at: At<'_>, value: &Value<'_>) -> Result<(), String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    text(at, fields.required("remote")?)?;
    text(at, fields.required("branch")?)?;
    for (_, file) in table(at, fields.required("commit")?)? {
        text(at, file)?;
    }
    fields.done()
}

/// Whether the answers of a second layer are stated, the layer waiting for
/// no section of a page, or wait for the sections that it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answers {
    /// The layer waits for no section, and no answer is a sketch.
    Stated,
    /// The layer waits for a section at least.
    Awaited,
}

/// Returns the command line of the table `value`, whose `exit` and `answer`
/// are read and not judged; where the answers are `Stated`, its answer is
/// no sketch.
fn command(at: At<'_>, value: &Value<'_>, answers: Answers) -> Result<Line, String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let given = fields.required("line")?;
    let line = text(at, given)?;
    if !(line == "ordy" || line.starts_with("ordy ")) {
        return Err(at.fault(
            given.span().start,
            "A line is one call of `ordy`, and opens with its name.",
        ));
    }
    if let Some(character) = read_otherwise(&line) {
        return Err(at.fault(given.span().start, &otherwise(character)));
    }
    let words = texts(at, fields.required("words")?)?;
    number(at, fields.required("exit")?)?;
    let answer = fields.required("answer")?;
    if answers == Answers::Stated && text(at, answer)?.starts_with("Sketch") {
        return Err(at.fault(
            answer.span().start,
            "The second layer waits for no section of a page, so its answers are stated and none is a sketch.",
        ));
    }
    fields.done()?;
    Ok(Line {
        typed: line,
        words,
        at: at.line(given.span().start),
    })
}

/// Returns what a failure says of a line that holds `character`, which a
/// terminal reads otherwise than the shells' `-c`.
fn otherwise(character: char) -> String {
    format!(
        "A line is one call of `ordy` that a terminal reads as the shells' `-c` does, and `{}` is read otherwise here.",
        character.escape_default()
    )
}

/// Returns the first character of `typed` that a terminal reads otherwise
/// than the shells' `-c` does, or that starts more than one call: one of
/// [`MORE_THAN_ONE`] anywhere; `#`, `{` or `}` outside quotes; `!` outside
/// single quotes, escaped or not; and a `\` that ends the line.
pub(crate) fn read_otherwise(typed: &str) -> Option<char> {
    if typed.ends_with('\\') {
        return Some('\\');
    }
    // The quote that is open, if any.
    let mut open: Option<char> = None;
    let mut characters = typed.chars();
    while let Some(character) = characters.next() {
        if MORE_THAN_ONE.contains(&character) {
            return Some(character);
        }
        match open {
            Some('\'') => {
                if character == '\'' {
                    open = None;
                }
            }
            Some(_) => match character {
                '"' => open = None,
                '\\' => {
                    if characters.next() == Some('!') {
                        return Some('!');
                    }
                }
                '!' => return Some(character),
                _ => {}
            },
            None => match character {
                '\'' | '"' => open = Some(character),
                '\\' => {
                    characters.next();
                }
                '#' | '!' | '{' | '}' => return Some(character),
                _ => {}
            },
        }
    }
    None
}

/// Returns each failure of `line`, of the case at `case`, under each of
/// `shells`, run in the empty `folder` with `ordy` handing its words to
/// the program `stand_in`: a line that a terminal reads otherwise, which
/// is run under no shell, a shell that is not on the machine, a run that
/// fails or writes to standard error, and words other than the case states.
pub(crate) fn handed(
    case: &str,
    line: &Line,
    shells: &[(&str, &[&str])],
    stand_in: &Path,
    folder: &Path,
) -> Vec<String> {
    if let Some(character) = read_otherwise(&line.typed) {
        return vec![format!("{case}:{}: {}", line.at, otherwise(character))];
    }
    let script = format!("ordy() {{ \"$ORDY_WORDS\" \"$@\"; }}\n{}\n", line.typed);
    let expected = format!("{}\n", json(&line.words));
    let mut failures = Vec::new();
    for (shell, starts) in shells {
        let run = Command::new(shell)
            .args(*starts)
            .arg(&script)
            .current_dir(folder)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("ORDY_WORDS", stand_in)
            .stdin(Stdio::null())
            .output();
        let place = format!("{case}:{}", line.at);
        match run {
            Err(error) if error.kind() == ErrorKind::NotFound => failures.push(format!(
                "{place}: `{shell}` is not on this machine, and each line of a case is run under bash and under zsh."
            )),
            Err(error) => failures.push(format!("{place}: `{shell}` could not be started: {error}.")),
            Ok(ran) => {
                let out = String::from_utf8_lossy(&ran.stdout);
                let err = String::from_utf8_lossy(&ran.stderr);
                if !ran.status.success() || !err.is_empty() {
                    failures.push(format!("{place}: under `{shell}` the line fails, {}: {}", ran.status, err.trim()));
                } else if out != expected {
                    failures.push(format!(
                        "{place}: under `{shell}` the line hands {} where the case states {}.",
                        out.trim(),
                        expected.trim()
                    ));
                }
            }
        }
    }
    failures
}
