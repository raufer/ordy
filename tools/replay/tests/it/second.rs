// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case's second layer: its tree, its command lines with the words that each hands to the program, its answers and the delivery that turns them green; and each command line run under bash and under zsh.
//!
//! The layer is a table of `delivery`, `tree` (each key a file's path, each
//! value its text) and `commands`, each a table of `line`, `words`, `exit`
//! and `answer`. The answers are read and not judged: the delivery that the
//! layer names judges them. Each line is run under each shell of [`SHELLS`],
//! in an empty folder, with `importa` a function that hands its words to the
//! stand-in program `words`; both shells must hand exactly the words that the
//! case states. So an unquoted pattern or parenthesis, which a shell reads
//! as its own, is a failure at its line.

use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, Stdio};

use replay::cases::{Block, json};
use toml::de::DeTable;

use crate::first::At;
use crate::first::fields::{Fields, list, number, table, text, texts};

/// The shells that each line is run under, each with the words that start
/// it with no file of its own settings and run the script that follows.
pub(crate) const SHELLS: [(&str, &[&str]); 2] = [
    ("bash", &["--noprofile", "--norc", "-c"]),
    ("zsh", &["-f", "-c"]),
];

/// The characters that end a command or start another program's work, which
/// no line of a case holds, so that each line is one call of `importa`.
const MORE_THAN_ONE: [char; 8] = ['\n', ';', '|', '&', '`', '$', '<', '>'];

/// One command line of a case, the words that it hands to the program, and
/// the byte of the block where it is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    /// The line, as a person or an agent types it.
    pub(crate) typed: String,
    /// The words that the line hands to `importa`.
    pub(crate) words: Vec<String>,
    /// The line of the case that gives it.
    pub(crate) at: usize,
}

/// Returns the delivery that the second layer `block` of the case at `case`
/// names, and its command lines; or the layer's first fault.
pub(crate) fn second_layer(case: &str, block: &Block) -> Result<(String, Vec<Line>), String> {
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
    let named = fields.required("delivery")?;
    let delivery = text(at, named)?;
    if !is_delivery(&delivery) {
        return Err(at.fault(named.span().start, &format!("`{delivery}` names no delivery: a delivery is `D` and two digits, and may end in `a` or `b`.")));
    }
    for (_, file) in table(at, fields.required("tree")?)? {
        text(at, file)?;
    }
    let mut lines = Vec::new();
    for item in list(at, fields.required("commands")?)? {
        lines.push(command(at, item)?);
    }
    fields.done()?;
    if lines.is_empty() {
        return Err(at.fault(0, "The second layer gives no command line."));
    }
    Ok((delivery, lines))
}

/// Returns the command line of the table `value`, whose `exit` and `answer`
/// are read and not judged.
fn command(at: At<'_>, value: &crate::first::fields::Value<'_>) -> Result<Line, String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let given = fields.required("line")?;
    let line = text(at, given)?;
    if !(line == "importa" || line.starts_with("importa ")) || line.contains(MORE_THAN_ONE) {
        return Err(at.fault(given.span().start, "A line is one call of `importa`, with no other command, pipe, redirection or substitution."));
    }
    let words = texts(at, fields.required("words")?)?;
    number(at, fields.required("exit")?)?;
    text(at, fields.required("answer")?)?;
    fields.done()?;
    Ok(Line {
        typed: line,
        words,
        at: at.line(given.span().start),
    })
}

/// Returns whether `name` is a delivery's: `D`, two digits, and `a` or `b` or nothing.
fn is_delivery(name: &str) -> bool {
    let mut characters = name.chars();
    characters.next() == Some('D')
        && characters
            .next()
            .is_some_and(|digit| digit.is_ascii_digit())
        && characters
            .next()
            .is_some_and(|digit| digit.is_ascii_digit())
        && matches!(characters.next(), None | Some('a' | 'b'))
        && characters.next().is_none()
}

/// Returns each failure of `line`, of the case at `case`, under each of
/// `shells`, run in the empty `folder` with `importa` handing its words to
/// the program `stand_in`: a shell that is not on the machine, a run that
/// fails or writes to standard error, and words other than the case states.
pub(crate) fn handed(
    case: &str,
    line: &Line,
    shells: &[(&str, &[&str])],
    stand_in: &Path,
    folder: &Path,
) -> Vec<String> {
    let script = format!(
        "importa() {{ \"$IMPORTA_WORDS\" \"$@\"; }}\n{}\n",
        line.typed
    );
    let expected = format!("{}\n", json(&line.words));
    let mut failures = Vec::new();
    for (shell, starts) in shells {
        let run = Command::new(shell)
            .args(*starts)
            .arg(&script)
            .current_dir(folder)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("IMPORTA_WORDS", stand_in)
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
