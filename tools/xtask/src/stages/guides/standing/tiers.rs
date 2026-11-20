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
//! Which command runs a whole tier is the guard's judgment, and no second
//! reading: [`shell::judge`], which refuses the same command to an agent
//! that would run it. So a guide may not teach what the guard would refuse:
//! `cargo xtask verify` with `--all`, and `cargo test`, `cargo t` or `cargo
//! nextest run` with `--workspace` or `--all`, or naming no crate, through a
//! wrapping word, a shell's `-c` and a variable set before it as the guard
//! reads them. A line of a code block that ends with a backslash is read
//! with the line after it, as a shell reads it, and a prompt, `$ ` before a
//! command, is taken off.
//!
//! Not held: a whole tier that a guide prescribes in the prose of another
//! section; a run of every test of the Python member; what the guard itself
//! does not judge, a script and a word that the shell builds as it runs
//! among it; and a line on which the guard first refuses something else,
//! a forced push or a skipped hook, which is read no further.

use crate::finding::Finding;
use crate::hook::shell::{self, Refusal};
use crate::stages::guides::markdown::blocks::{self, Block, Kind};
use crate::stages::guides::roster::Guide;

/// The lint's id.
pub const ID: &str = "GUIDE-007";

/// The section in which a code span is a command to run.
const COMMANDS: &str = "Commands";

/// What a command of a guide is taken to be checked out on: no branch that
/// the guard keeps from a push, since a guide's push is not this lint's.
const BRANCH: &str = "a-branch-of-a-change";

/// What stands before a command where a guide shows a prompt.
const PROMPT: &str = "$ ";

/// Names why a command runs a whole tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whole {
    /// `cargo xtask verify --all`: every stage over the whole workspace.
    EveryStage,
    /// A run of tests that asks for the workspace, or names no crate.
    EveryTest,
}

/// Returns `GUIDE-007`'s findings in one guide.
#[must_use]
pub fn findings(guide: &Guide) -> Vec<Finding> {
    let mut found = Vec::new();
    for block in blocks::read(&guide.text, guide.options()) {
        if block.kind == Kind::Code {
            for (line, command) in commands(&block) {
                found.extend(whole(&command).map(|why| finding(&guide.path, line, &command, why)));
            }
        } else if block.section == COMMANDS {
            for (line, span) in &block.spans {
                found.extend(whole(span).map(|why| finding(&guide.path, *line, span, why)));
            }
        }
    }
    found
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

/// The finding of one prescribed command.
fn finding(path: &str, line: u32, command: &str, why: Whole) -> Finding {
    let runs = match why {
        Whole::EveryStage => "runs every stage over the whole workspace",
        Whole::EveryTest => {
            "runs every test of the workspace, since it asks for the workspace or names no crate"
        }
    };
    Finding::new(
        ID,
        path,
        line,
        &format!(
            "The guide prescribes `{}`, which {runs}, and no guide prescribes a run of a whole tier",
            command.trim()
        ),
        "Prescribe `cargo xtask verify`, which runs what a change affects, or one crate's tests with `-p <crate>`; a rule that forbids the command names it in a code span of its prose, outside `## Commands`",
    )
}

/// Returns why the command line `line` runs a whole tier, when the guard
/// refuses it for that.
#[must_use]
pub fn whole(line: &str) -> Option<Whole> {
    let line = line.trim_start();
    let line = line.strip_prefix(PROMPT).unwrap_or(line);
    match shell::judge(line, Some(BRANCH))? {
        Refusal::WholeVerify => Some(Whole::EveryStage),
        Refusal::WholeTests(_) => Some(Whole::EveryTest),
        Refusal::SkippedHook(_)
        | Refusal::MovedHooks
        | Refusal::PushToMain
        | Refusal::PushUnnamed
        | Refusal::ForcedPush(_)
        | Refusal::Unread
        | Refusal::Aliased(_)
        | Refusal::OwnConfig(_) => None,
    }
}

#[cfg(test)]
mod tests;
