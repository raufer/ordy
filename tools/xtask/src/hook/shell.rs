// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guard: which shell commands an agent is refused, from the command's
//! text alone ([`judge`]), and what each refusal tells it to run instead
//! ([`Refusal::says`]).
//!
//! | Refused | The command lines |
//! |---|---|
//! | a whole tier | `cargo xtask verify` with `--all` after it; `cargo test`, `cargo t` and `cargo nextest run` (or `r`) with `--workspace` or `--all`, or naming no crate with `-p`, `--package` or `--manifest-path` |
//! | a skipped hook | `git commit`, `push`, `merge`, `pull`, `rebase` and `am` with `--no-verify`; `git commit` with `-n`; `core.hooksPath` given by `-c`, by `--config-env` or by a `GIT_CONFIG` variable, set by `git config` to anything but [`HOOKS`], or unset |
//! | a push to `main` | `git push` whose destination is `main`, by name, by a pattern that holds it, by `--all`, `--branches` or `--mirror`, or by naming no branch while `main` is checked out |
//! | a forced push | `git push` with `-f`, `--force`, `--force-with-lease`, `--force-if-includes`, `--mirror` or a `+` before a branch |
//!
//! A long option of git is read by any prefix that git would take for it,
//! `--no-verif` as `--no-verify`. A command is judged when its text names a
//! program and holds a word that a refusal needs ([`judged`]); the shim makes
//! the same test before it starts this program, so a line that fails it is
//! passed there. The program of a command is its first word after the
//! variables set for it, or after one of [`WRAPPERS`] the first word that
//! names a judged program. The script given to a shell with `-c`, or fed to
//! it by a here-document or a here-string, is judged as a line of its own.
//!
//! Not judged: a word that the shell builds when it runs (a variable, an
//! alias, a function's later call, `eval`, `xargs`, a brace or an escape
//! that it expands); a script piped into a shell; and a script file that a
//! line writes and then runs.

mod cargo;
mod git;
pub mod plain;

use crate::hook::words::{Simple, TooDeep, commands};

pub use plain::judged;

/// The one folder that `core.hooksPath` may be set to: git's own hooks, as
/// this repository keeps them.
pub const HOOKS: &str = "tools/xtask/hooks";

/// The words that only wrap a program: after one of them, the program is
/// the first word that names a judged one, whatever stands between.
pub const WRAPPERS: [&str; 29] = [
    "!",
    "{",
    "builtin",
    "caffeinate",
    "chrt",
    "command",
    "do",
    "doas",
    "elif",
    "else",
    "env",
    "exec",
    "function",
    "gtimeout",
    "if",
    "ionice",
    "nice",
    "nohup",
    "setsid",
    "stdbuf",
    "sudo",
    "taskset",
    "then",
    "time",
    "timeout",
    "unbuffer",
    "until",
    "while",
    "xcrun",
];

/// The shells whose script is judged as a line of its own.
pub const SHELLS: [&str; 6] = ["bash", "dash", "fish", "ksh", "sh", "zsh"];

/// The programs that set a variable for the commands after them.
const EXPORTS: [&str; 4] = ["declare", "export", "readonly", "typeset"];

/// How deep a script given to a shell may hold another before the line is
/// given up as unread.
const SCRIPTS: usize = 8;

/// Names why a command is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `verify --all`: every stage over the whole workspace.
    WholeVerify,
    /// Every test of the workspace; the text is the command, such as
    /// `cargo nextest run`.
    WholeTests(String),
    /// A git command that skips git's hooks; the text is the option.
    SkippedHook(String),
    /// A command that moves git's hooks away with `core.hooksPath`.
    MovedHooks,
    /// A push whose destination is `main`.
    PushToMain,
    /// A push that names no branch, where the branch checked out is unknown.
    PushUnnamed,
    /// A forced push; the text is the word that forces it.
    ForcedPush(String),
    /// A line that nests deeper than the guard reads.
    Unread,
}

impl Refusal {
    /// Returns what happened and what to run instead, in full sentences.
    #[must_use]
    pub fn says(&self) -> String {
        match self {
            Self::WholeVerify => "`cargo xtask verify --all` runs every stage over the whole workspace, which is CI's run. Run `cargo xtask verify`, which judges what the change affects.".to_owned(),
            Self::WholeTests(command) => format!(
                "`{command}` here runs every test of the workspace, which is CI's run. Run `cargo xtask verify --tests`, which runs every test of each crate the change touches, or name one crate, as in `cargo nextest run -p xtask`."
            ),
            Self::SkippedHook(option) => format!(
                "`{option}` skips git's own hooks, which judge a change before it leaves the machine. Run the same command without `{option}`, and mend what the hook reports."
            ),
            Self::MovedHooks => format!(
                "The command moves `core.hooksPath`, and git would then run no hook of this repository. Run the git command without it; the one value this repository sets is `git config core.hooksPath {HOOKS}`."
            ),
            Self::PushToMain => "The push writes to `main`, which moves by a merged pull request alone. Push the branch of the change, as in `git push origin HEAD:<branch>`, and open a pull request.".to_owned(),
            Self::PushUnnamed => "The push names no branch, and the branch that is checked out could not be read, so it may write to `main`. Name the branch, as in `git push origin HEAD:<branch>`.".to_owned(),
            Self::ForcedPush(word) => format!(
                "`{word}` forces the push, which rewrites commits that a review has read. Add a commit on top and run `git push` without it; to take in `main`, run `git merge origin/main`."
            ),
            Self::Unread => "The command nests `$(…)`, backticks or shells deeper than the guard reads, so it is refused unread. Run its inner commands one at a time.".to_owned(),
        }
    }
}

/// Returns why the command line is refused, or `None` when it goes ahead.
/// `branch` is the branch checked out, when it is known.
#[must_use]
pub fn judge(command: &str, branch: Option<&str>) -> Option<Refusal> {
    if !judged(command) {
        return None;
    }
    line(command, branch, 0)
}

/// Judges one line: the command's own, or a script given to a shell.
fn line(text: &str, branch: Option<&str>, depth: usize) -> Option<Refusal> {
    if depth > SCRIPTS {
        return Some(Refusal::Unread);
    }
    let read = match commands(text) {
        Ok(read) => read,
        Err(TooDeep) => return Some(Refusal::Unread),
    };
    read.iter().find_map(|simple| one(simple, branch, depth))
}

/// Names the programs that the guard judges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Program {
    Git,
    Cargo,
    Xtask,
    Shell,
}

/// Returns the judged program that `word` names, by its last part and in
/// any case of letters, as a volume that ignores case finds it.
fn named(word: &str) -> Option<Program> {
    let name = word.rsplit('/').next().unwrap_or(word).to_ascii_lowercase();
    match name.as_str() {
        "git" => Some(Program::Git),
        "cargo" => Some(Program::Cargo),
        "xtask" => Some(Program::Xtask),
        shell if SHELLS.contains(&shell) => Some(Program::Shell),
        _ => None,
    }
}

/// Judges one simple command.
fn one(simple: &Simple, branch: Option<&str>, depth: usize) -> Option<Refusal> {
    let words: Vec<&str> = simple.words.iter().map(String::as_str).collect();
    let set = words.iter().take_while(|word| is_assignment(word)).count();
    let (before, after) = words.split_at(set);
    if before.iter().any(|word| sets_hooks(word)) {
        return Some(Refusal::MovedHooks);
    }
    let (first, rest) = after.split_first()?;
    let name = first.rsplit('/').next().unwrap_or(first);
    if EXPORTS.contains(&name) {
        return rest
            .iter()
            .any(|word| sets_hooks(word))
            .then_some(Refusal::MovedHooks);
    }
    let at = if named(first).is_some() {
        0
    } else if WRAPPERS.contains(&name) {
        after.iter().position(|word| named(word).is_some())?
    } else {
        return None;
    };
    let (wrapped, found) = after.split_at(at);
    if wrapped.iter().any(|word| sets_hooks(word)) {
        return Some(Refusal::MovedHooks);
    }
    let (program, rest) = found.split_first()?;
    match named(program)? {
        Program::Git => git::judge(rest, branch),
        Program::Cargo => cargo::judge(rest),
        Program::Xtask => cargo::whole_verify(rest),
        Program::Shell => match script(rest) {
            Some(text) => line(text, branch, depth + 1),
            None => simple
                .fed
                .iter()
                .find_map(|text| line(text, branch, depth + 1)),
        },
    }
}

/// Whether the word sets a variable for the command: `NAME=value`.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && !name.starts_with(|first: char| first.is_ascii_digit())
            && name
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
    })
}

/// Whether the word sets one of git's `GIT_CONFIG` variables to something
/// that names `core.hooksPath`.
fn sets_hooks(word: &str) -> bool {
    is_assignment(word)
        && word.starts_with("GIT_CONFIG")
        && word.to_ascii_lowercase().contains("hookspath")
}

/// The script that a shell is given with `-c`: the word after the option.
fn script<'a>(rest: &[&'a str]) -> Option<&'a str> {
    let at = rest
        .iter()
        .position(|word| word.starts_with('-') && !word.starts_with("--") && word.contains('c'))?;
    rest.get(at + 1).copied()
}

/// Whether `word`, an option as written, is `option` or a prefix of it that
/// git takes for it: at least `least` characters, and cut at `=`.
fn abbreviates(word: &str, option: &str, least: usize) -> bool {
    let written = word.split_once('=').map_or(word, |(written, _)| written);
    written.len() >= least && option.starts_with(written)
}

#[cfg(test)]
mod tests;
