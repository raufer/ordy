// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guard: which shell commands an agent is refused, and what each
//! refusal says to run instead.
//!
//! [`judge`] decides from the command's text alone, and [`Refusal::says`]
//! words the refusal.
//!
//! | Refused | The command lines |
//! |---|---|
//! | a whole tier | `cargo xtask verify` with `--all` after it; `cargo test`, `cargo t` and `cargo nextest run` (or `r`, after nextest's own options) with `--workspace` or `--all`, or naming no crate with `-p`, `--package` or `--manifest-path`, each of which names one only with a name after it that is no pattern, or with a manifest below the top, and every name after `-p` or `--package` being such a name; the same behind a subcommand of cargo that runs them, by its shape (`WRAPPING` of `shell/cargo.rs`), as in `cargo hack test` and `cargo llvm-cov nextest`, and `cargo llvm-cov` with no command after it; none of them that only prints its help or its version, as `PRINTS` of `shell/cargo.rs` says |
//! | a skipped hook | `git commit`, `push`, `merge`, `pull`, `rebase` and `am` with `--no-verify`; `git commit` and `git am` with `-n`; `core.hooksPath` given by `-c`, by `--config-env` or by a `GIT_CONFIG` variable, set by `git config` to anything but [`HOOKS`], or unset |
//! | a configuration unread | `include.path` given by `-c` or `--config-env`, and `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_SYSTEM` set on the line: a file that may move the hooks; an alias of git made on the line, which hides the command it runs |
//! | a push to `main` | `git push` or `git send-pack` whose destination is `main`, by name, by a pattern that holds it, by `--all`, `--branches` or `--mirror`, or by naming no branch while `main` is checked out |
//! | a forced push | `git push` or `git send-pack` with `-f`, `--force`, `--force-with-lease`, `--force-if-includes`, `--mirror` or a `+` before a branch |
//! | a merge, an approval or a dismissal by hand | `gh pr merge`, but where it turns an armed merge off or prints its help; `gh pr review` with `--approve` or `-a`; `gh api` with a write to a path, or a query that names a mutation, that merges a pull request, approves one or dismisses a review, as `shell/gh.rs` lists them |
//!
//! A long option of git is read by any prefix that git would take for it,
//! `--no-verif` as `--no-verify`. A command is judged when its text holds
//! all the words that one refusal needs ([`judged`]); the shim makes the
//! same test before it starts this program, so a line that fails it is
//! passed there. The program of a command is its first word after the
//! variables set for it, or what a wrapping word runs, by its shape
//! ([`wrap::WRAPPERS`]). One of git's own programs, `git-push`, is read as
//! `git push`, and `cargo-nextest` as cargo. The script given to a shell
//! with `-c`, or fed to it by a here-document or a here-string, is judged as
//! a line of its own. The words after a script that the line runs are
//! judged as a command of their own, since a script may run its arguments:
//! after a shell, `.` or `source` ([`wrap::given`]), and after a file that
//! is run by its own name and ends in `.` and a shell's name
//! ([`wrap::is_script`]). A script that runs a script is read
//! eight deep, as a script that holds one is.
//!
//! Not judged: a word that the shell builds when it runs (a variable, an
//! alias, a function's later call, `eval`, `xargs`, a brace or an escape
//! that it expands); a word that runs its arguments and is neither a
//! wrapping word of the table nor a script that the line runs; a
//! subcommand of cargo that runs the tests and is not in the table of
//! `shell/cargo.rs`, as `cargo watch -x test`, or that is started by its
//! own program's name, as `cargo-hack hack test` and
//! `cargo-llvm-cov llvm-cov`; a run of tests from a folder below the top
//! that names its own manifest, `Cargo.toml`, which is refused as naming
//! none; a script piped into a shell; a script file that a line writes
//! and then runs; a command of `gh` under an alias or in an extension; a
//! query or a body that `gh api` takes from a file or a pipe; another
//! client of GitHub's API; and a write to `main` through that API that
//! is no merge of a pull request, which is for the rules of `main` to
//! refuse, as `.github/rules.toml` states them.

mod cargo;
mod gh;
mod git;
pub mod plain;
pub mod wrap;

use crate::hook::words::{Simple, TooDeep, commands};

pub use plain::judged;
use wrap::WRAPPERS;

/// The one folder that `core.hooksPath` may be set to: git's own hooks, as
/// this repository keeps them.
pub const HOOKS: &str = "tools/xtask/hooks";

/// The shells whose script is judged as a line of its own.
pub const SHELLS: [&str; 6] = ["bash", "dash", "fish", "ksh", "sh", "zsh"];

/// The words that run a script in the shell at hand.
const SOURCES: [&str; 2] = [".", "source"];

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
    /// An alias of git made on the line; the text is the word that makes it.
    Aliased(String),
    /// A configuration given to git that the guard does not read; the text
    /// is the word that gives it.
    OwnConfig(String),
    /// A pull request merged by hand, at once, armed or queued.
    MergedByHand,
    /// A pull request approved by hand.
    ApprovedByHand,
    /// A review dismissed by hand.
    DismissedByHand,
}

impl Refusal {
    /// Returns what happened and what to run instead, in full sentences.
    #[must_use]
    pub fn says(&self) -> String {
        format!("{} {}", self.why(), self.instead())
    }

    /// Returns what happened, as one sentence: the first of what
    /// [`Refusal::says`], and what a lint that holds a guide to the guard
    /// gives as the guard's own reason.
    #[must_use]
    pub fn why(&self) -> String {
        match self {
            Self::WholeVerify => "`cargo xtask verify --all` runs every stage over the whole workspace, which is CI's run.".to_owned(),
            Self::WholeTests(command) => format!(
                "`{command}` here runs every test of the workspace, which is CI's run."
            ),
            Self::SkippedHook(option) => format!(
                "`{option}` skips git's own hooks, which judge a change before it leaves the machine."
            ),
            Self::MovedHooks => "The command moves `core.hooksPath`, and git would then run no hook of this repository.".to_owned(),
            Self::PushToMain => "The push writes to `main`, which moves by a merged pull request alone.".to_owned(),
            Self::PushUnnamed => "The push names no branch, and the branch that is checked out could not be read, so it may write to `main`.".to_owned(),
            Self::ForcedPush(word) => format!(
                "`{word}` forces the push, which rewrites commits that a review has read."
            ),
            Self::Aliased(word) => format!(
                "`{word}` makes an alias of git on the line, which hides the command that it runs from the guard."
            ),
            Self::OwnConfig(word) => format!(
                "`{word}` gives git a configuration that the guard does not read, and it may move `core.hooksPath`."
            ),
            Self::Unread => "The command nests `$(…)`, backticks or shells deeper than the guard reads, so it is refused unread.".to_owned(),
            Self::MergedByHand => "The command merges a pull request by hand, or arms its merge, and a change reaches `main` by `cargo xtask land` alone.".to_owned(),
            Self::ApprovedByHand => "The command approves a pull request, and an agent approves nothing.".to_owned(),
            Self::DismissedByHand => "The command dismisses a review, and an agent dismisses nothing.".to_owned(),
        }
    }

    /// Returns what to run instead, in full sentences: the rest of what
    /// [`Refusal::says`].
    #[must_use]
    pub fn instead(&self) -> String {
        match self {
            Self::WholeVerify => "Run `cargo xtask verify`, which judges what the change affects.".to_owned(),
            Self::WholeTests(_) => "Run `cargo xtask verify --tests`, which runs every test of each crate the change touches, or name one crate, as in `cargo nextest run -p xtask`.".to_owned(),
            Self::SkippedHook(option) => format!(
                "Run the same command without `{option}`, and mend what the hook reports."
            ),
            Self::MovedHooks => format!(
                "Run the git command without it; the one value this repository sets is `git config core.hooksPath {HOOKS}`."
            ),
            Self::PushToMain => "Push the branch of the change, as in `git push origin HEAD:<branch>`, and open a pull request.".to_owned(),
            Self::PushUnnamed => "Name the branch, as in `git push origin HEAD:<branch>`.".to_owned(),
            Self::ForcedPush(_) => "Add a commit on top and run `git push` without it; to take in `main`, run `git merge origin/main`.".to_owned(),
            Self::Aliased(_) => "Run the command by its own name.".to_owned(),
            Self::OwnConfig(_) => "Run the git command without it.".to_owned(),
            Self::Unread => "Run its inner commands one at a time.".to_owned(),
            Self::MergedByHand => "Run `cargo xtask land <n>`, which judges the pull request and merges what nothing holds, as the skill `shipping` says.".to_owned(),
            Self::ApprovedByHand => "Leave an approval to a person, who gives it in GitHub; a change lands by `cargo xtask land <n>`, on its recorded reads.".to_owned(),
            Self::DismissedByHand => "Answer the review, and leave its dismissal to a person, who makes it in GitHub.".to_owned(),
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
    Gh,
    Shell,
}

/// Returns the judged program that `name` is, a word's last part in small
/// letters: git and each of its own programs, cargo and `cargo-nextest`,
/// the tool, `gh`, and a shell or one of the two words that run a script
/// in the shell at hand.
fn named(name: &str) -> Option<Program> {
    match name {
        "git" => Some(Program::Git),
        own if own.starts_with("git-") => Some(Program::Git),
        "cargo" | "cargo-nextest" => Some(Program::Cargo),
        "xtask" => Some(Program::Xtask),
        "gh" => Some(Program::Gh),
        shell if SHELLS.contains(&shell) || SOURCES.contains(&shell) => Some(Program::Shell),
        _ => None,
    }
}

/// Judges one simple command.
fn one(simple: &Simple, branch: Option<&str>, depth: usize) -> Option<Refusal> {
    let words: Vec<&str> = simple.words.iter().map(String::as_str).collect();
    run(&words, &simple.fed, branch, depth)
}

/// Judges the words of one command: the variables set for it, then its
/// program, or what a wrapping word runs.
fn run(words: &[&str], fed: &[String], branch: Option<&str>, depth: usize) -> Option<Refusal> {
    if depth > SCRIPTS {
        return Some(Refusal::Unread);
    }
    let set = words.iter().take_while(|word| is_assignment(word)).count();
    let (before, after) = words.split_at(set);
    if let Some(refusal) = before.iter().find_map(|word| configures(word)) {
        return Some(refusal);
    }
    let (first, rest) = after.split_first()?;
    let written = first.rsplit('/').next().unwrap_or(first);
    if EXPORTS.contains(&written) {
        return rest.iter().find_map(|word| configures(word));
    }
    let name = written.to_ascii_lowercase();
    let Some(program) = named(&name) else {
        let Some(wrapper) = WRAPPERS.iter().find(|wrapper| wrapper.name == written) else {
            return wrap::is_script(&name)
                .then(|| wrap::past_options(rest))
                .and_then(|command| run(command, fed, branch, depth));
        };
        let runs = wrap::runs(wrapper, rest);
        return runs
            .lines
            .iter()
            .find_map(|text| line(text, branch, depth + 1))
            .or_else(|| {
                runs.commands
                    .iter()
                    .find_map(|command| run(command, fed, branch, depth))
            });
    };
    match program {
        Program::Git => {
            let own = name.strip_prefix("git-");
            let all: Vec<&str> = own.into_iter().chain(rest.iter().copied()).collect();
            git::judge(&all, branch)
        }
        Program::Cargo => cargo::judge(rest),
        Program::Xtask => cargo::whole_verify(rest),
        Program::Gh => gh::judge(rest, fed),
        Program::Shell => match script(rest) {
            Some(text) => line(text, branch, depth + 1),
            None => fed.iter().find_map(|text| line(text, branch, depth + 1)),
        }
        .or_else(|| {
            wrap::given(rest)
                .into_iter()
                .find_map(|command| run(command, fed, branch, depth + 1))
        }),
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

/// Returns the refusal that a word earns by setting one of git's
/// `GIT_CONFIG` variables: one that names `core.hooksPath`, one that gives
/// git a file of configuration, or one that names an alias or an include.
fn configures(word: &str) -> Option<Refusal> {
    let (name, value) = word.split_once('=').filter(|_| is_assignment(word))?;
    if !name.starts_with("GIT_CONFIG") {
        return None;
    }
    let value = value.to_ascii_lowercase();
    if value.contains("hookspath") {
        Some(Refusal::MovedHooks)
    } else if matches!(name, "GIT_CONFIG_GLOBAL" | "GIT_CONFIG_SYSTEM") || includes(&value) {
        Some(Refusal::OwnConfig(name.to_owned()))
    } else if value.starts_with("alias.") {
        Some(Refusal::Aliased(name.to_owned()))
    } else {
        None
    }
}

/// Whether the key, in small letters, includes a file of configuration.
fn includes(key: &str) -> bool {
    key.starts_with("include.") || key.starts_with("includeif.")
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
