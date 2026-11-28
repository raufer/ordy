// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-007`: no guide prescribes a command that the guard refuses to an
//! agent, a run of a whole tier first among them, so that an agent that
//! follows a guide is never stopped by the guard, runs what its change
//! affects, and leaves the rest to the pull request's run.
//!
//! A guide prescribes a command where it writes one to be run: on a line of
//! a code block, anywhere in the guide, that states no language (a bare
//! fence, an indented block), a shell that the guard reads
//! ([`shell::SHELLS`], the one list of them), or a name for a shell or its
//! session ([`SESSIONS`]); and in a code span under `## Commands`, a section
//! of that very title. The language is the first word after the fence, in
//! any case, without the `{.` and `}` of pandoc's form ([`blocks`]). A code
//! block of any other stated language, `text` or `markdown` or `rust`, is an
//! example, and a code span in prose anywhere else only names a command,
//! which is how a rule forbids one: neither is judged. The lint tells them
//! apart by where the command stands, and reads no intent.
//!
//! Which command is refused, and why, is the guard's judgment, and no
//! second reading: [`shell::judge`], which refuses the same command to an
//! agent that would run it, and whose own reason the finding gives
//! ([`Refusal::why`]). So a guide may not teach what the guard would
//! refuse, for any of its reasons: a run of a whole tier, a skipped hook,
//! hooks moved away, a push to `main`, a forced push, a configuration or an
//! alias that it does not read, a merge, an approval or a dismissal made by
//! hand, a call of `gh` that the guard cannot read. A line of a code block that ends with a
//! backslash is read with the line after it, as a shell reads it, and a
//! prompt, `$ ` before a command, is taken off. A push that names no branch
//! is read on a branch of a change, where the guard passes it.
//!
//! Not held: a command that a guide prescribes in the prose of another
//! section; a block of PowerShell, or of any shell that the guard does not
//! read; a run of every test of the Python member; and what the guard
//! itself does not judge, which the head of `src/hook/shell.rs` lists.

use crate::finding::Finding;
use crate::hook::shell::{self, Refusal};
use crate::stages::guides::markdown::blocks::{self, Block, Kind};
use crate::stages::guides::roster::Guide;

/// The lint's id.
pub const LINT: &str = "GUIDE-007";

/// The section in which a code span is a command to run.
const COMMANDS: &str = "Commands";

/// The names that a code block states for a shell, or for a session in
/// one, whichever shell it is: beside these, a block states a shell by one
/// of the names that the guard reads, [`shell::SHELLS`].
pub const SESSIONS: [&str; 6] = [
    "shell",
    "console",
    "shell-session",
    "shellsession",
    "sh-session",
    "zsh-session",
];

/// What a command of a guide is taken to be checked out on: a branch of a
/// change, so that a push that names no branch is read as the guard reads
/// it there, and passed.
const BRANCH: &str = "a-branch-of-a-change";

/// What stands before a command where a guide shows a prompt.
const PROMPT: &str = "$ ";

/// Returns `GUIDE-007`'s findings in one guide.
#[must_use]
pub fn findings(guide: &Guide) -> Vec<Finding> {
    let mut found = Vec::new();
    for block in blocks::read(&guide.text, guide.options()) {
        if block.kind == Kind::Code {
            if !of_a_shell(&block.language) {
                continue;
            }
            for (line, command) in commands(&block) {
                found.extend(
                    refused(&command).map(|why| finding(&guide.path, line, &command, &why)),
                );
            }
        } else if block.section == COMMANDS {
            for (line, span) in &block.spans {
                found.extend(refused(span).map(|why| finding(&guide.path, *line, span, &why)));
            }
        }
    }
    found
}

/// Whether a code block that states `language` holds commands to run: it
/// states none, a shell that the guard reads, or a name for a shell or its
/// session.
fn of_a_shell(language: &str) -> bool {
    language.is_empty() || shell::SHELLS.contains(&language) || SESSIONS.contains(&language)
}

/// The commands of a code block: its lines, a line that ends with a
/// backslash joined to the line after it, each with the number of its first
/// line.
fn commands(block: &Block) -> Vec<(u32, String)> {
    let mut found: Vec<(u32, String)> = Vec::new();
    let mut joins = false;
    for (line, text) in block.lines() {
        let (text, goes_on) = match text.strip_suffix('\\') {
            Some(rest) => (rest, true),
            None => (text, false),
        };
        match found.last_mut().filter(|_| joins) {
            Some((_, command)) => command.push_str(text),
            None => found.push((line, text.to_owned())),
        }
        joins = goes_on;
    }
    found
}

/// The finding of one prescribed command, which the guard refuses for
/// `why`: the guard's own reason, and what it says to run instead.
fn finding(path: &str, line: u32, command: &str, why: &Refusal) -> Finding {
    Finding::new(
        LINT,
        path,
        line,
        &format!(
            "The guide prescribes `{}`, which the guard refuses to an agent. {}",
            command.trim(),
            why.why()
        ),
        &format!(
            "{} A guide prescribes what the guard passes; a rule that forbids a command names it in a code span of its prose, outside `## Commands`",
            why.instead()
        ),
    )
}

/// Returns why the guard refuses the command line `line` to an agent, or
/// `None` when it passes it.
#[must_use]
pub fn refused(line: &str) -> Option<Refusal> {
    let line = line.trim_start();
    let line = line.strip_prefix(PROMPT).unwrap_or(line);
    shell::judge(line, Some(BRANCH))
}

#[cfg(test)]
mod tests;
