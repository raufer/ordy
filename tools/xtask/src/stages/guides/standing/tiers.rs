// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-007`: no guide prescribes a run of a whole tier, so that an agent
//! runs what its change affects and the pull request's run judges the rest.
//!
//! A guide prescribes a command where it writes one to be run: on a line of
//! a code block, fenced or indented, anywhere in the guide, and in a code
//! span under `## Commands`. A code span in prose anywhere else only names a
//! command, which is how a rule forbids one, and is not judged: the lint
//! tells the two apart by where the command stands, and reads no intent.
//!
//! A command is read as its words, parted by white space, each without the
//! quotes and the round brackets around it, up to a word that opens with
//! `#`; `&&`, `||`, `;` and `|` part one command from the next, with or
//! without space around them. After the word `cargo`, wherever it
//! stands in a command, and a toolchain such as `+stable`:
//!
//! - `xtask verify` with `--all` runs every stage over the whole workspace;
//! - `test`, `t`, `nextest run` or `nextest r` runs the tests of the whole
//!   workspace unless it names a crate with `-p` or `--package`, and with
//!   `--workspace` or `--all` whatever it names.
//!
//! What follows a `--` is the program's own and is not read. Not held: a
//! whole tier that a guide prescribes in the prose of another section, a run
//! of every test of the Python member, the tool run otherwise than as `cargo
//! xtask`, and a command that reaches cargo through a script.

use crate::finding::Finding;
use crate::stages::guides::markdown::blocks::{self, Kind};
use crate::stages::guides::roster::Guide;

/// The lint's id.
pub const ID: &str = "GUIDE-007";

/// The section in which a code span is a command to run.
const COMMANDS: &str = "Commands";

/// The marks that part one command of a line from the next. `|` stands
/// last, so that the two of `||` are parted as one mark first.
const PARTS: [&str; 4] = ["&&", "||", ";", "|"];

/// Names why a command runs a whole tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whole {
    /// `cargo xtask verify --all`.
    EveryStage,
    /// A run of tests that names no crate.
    NoCrate,
    /// A run of tests with `--workspace` or `--all`.
    Workspace,
}

/// Returns `GUIDE-007`'s findings in one guide.
#[must_use]
pub fn findings(guide: &Guide) -> Vec<Finding> {
    let mut found = Vec::new();
    for block in blocks::read(&guide.text, guide.options()) {
        if block.kind == Kind::Code {
            for (line, command) in block.lines() {
                found.extend(whole(command).map(|why| finding(&guide.path, line, command, why)));
            }
        } else if block.section == COMMANDS {
            for (line, span) in &block.spans {
                found.extend(whole(span).map(|why| finding(&guide.path, *line, span, why)));
            }
        }
    }
    found
}

/// The finding of one prescribed command.
fn finding(path: &str, line: u32, command: &str, why: Whole) -> Finding {
    let runs = match why {
        Whole::EveryStage => "runs every stage over the whole workspace",
        Whole::NoCrate => "names no crate, and so runs the tests of the whole workspace",
        Whole::Workspace => "asks for the tests of the whole workspace",
    };
    Finding::new(
        ID,
        path,
        line,
        &format!(
            "The guide prescribes `{}`, which {runs}, and no guide prescribes a run of a whole tier",
            uncommented(command).join(" ")
        ),
        "Prescribe `cargo xtask verify`, which runs what a change affects, or one crate's tests with `-p <crate>`; a rule that forbids the command names it in a code span of its prose, outside `## Commands`",
    )
}

/// The words of a command line, up to a word that opens a comment.
fn uncommented(line: &str) -> Vec<&str> {
    line.split_whitespace()
        .take_while(|word| !word.starts_with('#'))
        .collect()
}

/// Returns why the command line `line` runs a whole tier, when it does.
#[must_use]
pub fn whole(line: &str) -> Option<Whole> {
    // A mark that parts two commands parts them with no space around it too.
    let spaced = PARTS
        .iter()
        .fold(line.to_owned(), |text, part| text.replace(part, &format!(" {part} ")));
    let words: Vec<&str> = uncommented(&spaced)
        .into_iter()
        .map(|word| word.trim_matches(['\'', '"', '`', '(', ')']))
        .collect();
    words
        .split(|word| PARTS.contains(word))
        .find_map(command)
}

/// Why one command, as its words, runs a whole tier.
fn command(words: &[&str]) -> Option<Whole> {
    words
        .iter()
        .enumerate()
        .filter(|(_, word)| **word == "cargo")
        .find_map(|(at, _)| {
            let rest = words.get(at + 1..).unwrap_or_default();
            let rest = match rest.split_first() {
                Some((toolchain, after)) if toolchain.starts_with('+') => after,
                Some(_) | None => rest,
            };
            cargo(rest)
        })
}

/// Why what follows `cargo` runs a whole tier.
fn cargo(rest: &[&str]) -> Option<Whole> {
    // What follows `--` is the program's own, and no word of cargo's.
    let rest = rest.split(|word| *word == "--").next().unwrap_or_default();
    let has = |flag: &str| rest.contains(&flag);
    match rest {
        ["xtask", "verify", ..] => has("--all").then_some(Whole::EveryStage),
        ["test" | "t", ..] | ["nextest", "run" | "r", ..] => {
            if has("--workspace") || has("--all") {
                Some(Whole::Workspace)
            } else if names_a_crate(rest) {
                None
            } else {
                Some(Whole::NoCrate)
            }
        }
        _ => None,
    }
}

/// Whether the words name a crate: `-p` or `--package` with a name after
/// it, as the next word or after `=`, or `-p` with the name joined to it.
fn names_a_crate(rest: &[&str]) -> bool {
    rest.iter().enumerate().any(|(at, word)| {
        let next = rest.get(at + 1).is_some_and(|name| !name.starts_with('-'));
        match *word {
            "-p" | "--package" => next,
            joined => {
                joined
                    .strip_prefix("--package=")
                    .is_some_and(|name| !name.is_empty())
                    || (joined.starts_with("-p") && !joined.starts_with("--") && joined.len() > 2)
            }
        }
    })
}

#[cfg(test)]
mod tests;
