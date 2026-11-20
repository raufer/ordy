// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guard: which shell commands an agent is refused, from the command's
//! text alone ([`judge`]), and what each refusal tells it to run instead
//! ([`Refusal::says`]).
//!
//! | Refused | The command lines |
//! |---|---|
//! | a whole tier | `cargo xtask verify` with `--all`; `cargo test` and `cargo nextest run` with `--workspace` or `--all`, or naming no crate with `-p`, `--package` or `--manifest-path` |
//! | a skipped hook | any `git` command with `--no-verify`; `git commit` with `-n`; `core.hooksPath` given by `-c`, by `--config-env` or by a `GIT_CONFIG` variable, or set by `git config` to anything but [`HOOKS`], or unset |
//! | a push to `main` | `git push` whose destination is `main`, by name, by `--all`, `--branches` or `--mirror`, or by naming no branch while `main` is checked out |
//! | a forced push | `git push` with `-f`, `--force`, `--force-with-lease`, `--force-if-includes`, `--mirror` or a `+` before a branch |
//!
//! A command is judged when its text holds one of the words of [`judged`],
//! which the shim tests before it starts this program: a line that holds none
//! is passed there. The program of a command is its first word after the
//! variables set for it, the words of [`WRAPPERS`] and their options; the script given to a
//! shell with `-c` is judged as a line of its own. Not judged: a word that
//! the shell builds when it runs (a variable, an alias, `eval`), and a
//! command that names its branch through one.

use crate::hook::words::{TooDeep, commands};

/// The one folder that `core.hooksPath` may be set to: git's own hooks, as
/// this repository keeps them.
pub const HOOKS: &str = "tools/xtask/hooks";

/// The words before a program that only wrap it.
pub const WRAPPERS: [&str; 17] = [
    "!", "{", "builtin", "command", "do", "elif", "else", "env", "exec", "if", "nice", "nohup",
    "sudo", "then", "time", "until", "while",
];

/// The shells whose `-c` script is judged as a line of its own.
const SHELLS: [&str; 4] = ["bash", "dash", "sh", "zsh"];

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

/// Returns whether `text` holds a word that a refused command must hold: the
/// test that the shim makes on the harness's input before it starts this
/// program, so that a command the guard would pass starts none.
#[must_use]
pub fn judged(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    ["push", "commit", "no-verify"]
        .iter()
        .any(|word| text.contains(*word))
        || lower.contains("hookspath")
        || (text.contains("cargo") && text.contains("test"))
        || (text.contains("xtask") && text.contains("--all"))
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
    read.iter().find_map(|words| simple(words, branch, depth))
}

/// Judges one simple command.
fn simple(words: &[String], branch: Option<&str>, depth: usize) -> Option<Refusal> {
    if words.iter().any(|word| sets_hooks_by_variable(word)) {
        return Some(Refusal::MovedHooks);
    }
    let mut rest = words
        .iter()
        .map(String::as_str)
        .skip_while(|word| is_assignment(word) || WRAPPERS.contains(word) || word.starts_with('-'));
    let program = rest.next()?;
    let rest: Vec<&str> = rest.collect();
    match program.rsplit('/').next().unwrap_or(program) {
        "git" => git(&rest, branch),
        "cargo" => cargo(&rest),
        "xtask" => whole_verify(&rest),
        shell if SHELLS.contains(&shell) => {
            script(&rest).and_then(|text| line(text, branch, depth + 1))
        }
        _ => None,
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

/// Whether the word gives git a configuration that names `core.hooksPath`
/// through one of its `GIT_CONFIG` variables.
fn sets_hooks_by_variable(word: &str) -> bool {
    word.starts_with("GIT_CONFIG") && word.to_ascii_lowercase().contains("hookspath")
}

/// Whether the text names the key `core.hooksPath`, which git reads in any
/// case, alone or before `=`.
fn names_hooks(text: &str) -> bool {
    let key = text.split_once('=').map_or(text, |(key, _)| key);
    key.eq_ignore_ascii_case("core.hookspath")
}

/// The script that a shell is given with `-c`: the word after the option.
fn script<'a>(rest: &[&'a str]) -> Option<&'a str> {
    let at = rest
        .iter()
        .position(|word| word.starts_with('-') && !word.starts_with("--") && word.contains('c'))?;
    rest.get(at + 1).copied()
}

/// Judges a git command: the words after `git`.
fn git(rest: &[&str], branch: Option<&str>) -> Option<Refusal> {
    let mut words = rest.iter().copied();
    let mut command = None;
    while let Some(word) = words.next() {
        match word {
            "-c" | "--config-env" => {
                if words.next().is_some_and(names_hooks) {
                    return Some(Refusal::MovedHooks);
                }
            }
            "-C" | "--git-dir" | "--work-tree" | "--namespace" | "--exec-path" => {
                words.next();
            }
            option if option.starts_with('-') => {
                let given = option.strip_prefix("--config-env=");
                if given.is_some_and(names_hooks) {
                    return Some(Refusal::MovedHooks);
                }
            }
            other => {
                command = Some(other);
                break;
            }
        }
    }
    let rest: Vec<&str> = words.take_while(|word| *word != "--").collect();
    if rest.contains(&"--no-verify") {
        return Some(Refusal::SkippedHook("--no-verify".to_owned()));
    }
    match command? {
        "commit" => commit(&rest),
        "push" => push(&rest, branch),
        "config" => config(&rest),
        _ => None,
    }
}

/// The options of `git commit` that take the next word as their value.
const COMMIT_VALUES: [&str; 12] = [
    "--author",
    "--cleanup",
    "--date",
    "--file",
    "--fixup",
    "--message",
    "--pathspec-from-file",
    "--reedit-message",
    "--reuse-message",
    "--squash",
    "--template",
    "--trailer",
];

/// Judges `git commit`: `-n`, alone or among other short options, skips the
/// hooks. The value of an option is no option.
fn commit(rest: &[&str]) -> Option<Refusal> {
    let mut words = rest.iter().copied();
    while let Some(word) = words.next() {
        if COMMIT_VALUES.contains(&word) {
            words.next();
        } else if let Some(cluster) = short(word) {
            // After one of these letters, the rest of the word is its value;
            // when nothing follows it, the next word is.
            let (flags, value) =
                cluster
                    .find(['m', 'F', 'C', 'c', 't', 'S', 'u'])
                    .map_or((cluster, None), |at| {
                        let (flags, value) = cluster.split_at(at);
                        (flags, Some(value))
                    });
            if flags.contains('n') {
                return Some(Refusal::SkippedHook("-n".to_owned()));
            }
            if value.is_some_and(|value| value.len() == 1 && !value.starts_with(['S', 'u'])) {
                words.next();
            }
        }
    }
    None
}

/// The letters of a word of short options, such as `anm` of `-anm`.
fn short(word: &str) -> Option<&str> {
    word.strip_prefix('-')
        .filter(|cluster| !cluster.is_empty() && !cluster.starts_with('-'))
}

/// Judges `git push`: a forced push, then a push to `main`.
fn push(rest: &[&str], branch: Option<&str>) -> Option<Refusal> {
    let mut named = Vec::new();
    let mut every_branch = false;
    let mut words = rest.iter().copied();
    while let Some(word) = words.next() {
        match word {
            "--force" | "--force-if-includes" | "--mirror" => {
                return Some(Refusal::ForcedPush(word.to_owned()));
            }
            "--all" | "--branches" => every_branch = true,
            "--push-option" | "--repo" | "--receive-pack" | "--exec" => {
                words.next();
            }
            option if option.starts_with("--force-with-lease") => {
                return Some(Refusal::ForcedPush("--force-with-lease".to_owned()));
            }
            option if option.starts_with("--") => {}
            option => match short(option) {
                Some(cluster) => {
                    let flags = cluster.split('o').next().unwrap_or(cluster);
                    if flags.contains('f') {
                        return Some(Refusal::ForcedPush("-f".to_owned()));
                    }
                    if flags.len() < cluster.len() && cluster.ends_with('o') {
                        words.next();
                    }
                }
                None => named.push(option),
            },
        }
    }
    let branches = named.get(1..).unwrap_or_default();
    if let Some(forced) = branches.iter().find(|branch| branch.starts_with('+')) {
        return Some(Refusal::ForcedPush((*forced).to_owned()));
    }
    if every_branch || branches.iter().any(|named| destination(named) == "main") {
        return Some(Refusal::PushToMain);
    }
    let checked_out = branches.is_empty()
        || branches
            .iter()
            .any(|named| matches!(destination(named), "HEAD" | "@"));
    if !checked_out {
        return None;
    }
    match branch {
        Some("main") => Some(Refusal::PushToMain),
        Some(_) => None,
        None => Some(Refusal::PushUnnamed),
    }
}

/// The branch that a word of `git push` writes to: what follows its last
/// `:`, else the word itself, without `refs/heads/`.
fn destination(named: &str) -> &str {
    let written = named.rsplit(':').next().unwrap_or(named);
    written.strip_prefix("refs/heads/").unwrap_or(written)
}

/// Judges `git config`: setting `core.hooksPath` to anything but [`HOOKS`],
/// or unsetting it, moves the hooks. Reading it does not.
fn config(rest: &[&str]) -> Option<Refusal> {
    let at = rest.iter().position(|word| names_hooks(word))?;
    let unsets = rest
        .iter()
        .any(|word| matches!(*word, "--unset" | "--unset-all" | "unset"));
    let value = rest
        .get(at + 1..)
        .unwrap_or_default()
        .iter()
        .find(|word| !word.starts_with('-'));
    let inline = rest
        .get(at)
        .and_then(|word| word.split_once('='))
        .map(|(_, value)| value);
    let moved = value
        .copied()
        .or(inline)
        .is_some_and(|value| value != HOOKS);
    (unsets || moved).then_some(Refusal::MovedHooks)
}

/// Judges a cargo command: the words after `cargo`.
fn cargo(rest: &[&str]) -> Option<Refusal> {
    let mut words = rest.iter().copied();
    let mut command = None;
    while let Some(word) = words.next() {
        match word {
            "--config" | "--color" | "-C" | "-Z" => {
                words.next();
            }
            option if option.starts_with(['-', '+']) => {}
            other => {
                command = Some(other);
                break;
            }
        }
    }
    let rest: Vec<&str> = words.collect();
    match command? {
        "xtask" => whole_verify(&rest),
        "run" if names_crate(&rest, "xtask") => whole_verify(&rest),
        "test" => whole_tests(&rest, "cargo test"),
        "nextest" if rest.first() == Some(&"run") => whole_tests(&rest, "cargo nextest run"),
        _ => None,
    }
}

/// Whether the words choose the crate `wanted` with `-p` or `--package`.
fn names_crate(rest: &[&str], wanted: &str) -> bool {
    rest.windows(2).any(|pair| {
        matches!(pair, [option, name] if matches!(*option, "-p" | "--package") && *name == wanted)
    }) || rest.iter().any(|word| {
        word.strip_prefix("--package=")
            .or(word.strip_prefix("-p"))
            .is_some_and(|name| name == wanted)
    })
}

/// Judges the words given to the tool: `verify` with `--all` after it.
fn whole_verify(rest: &[&str]) -> Option<Refusal> {
    let at = rest.iter().position(|word| *word == "verify")?;
    rest.get(at..)
        .unwrap_or_default()
        .contains(&"--all")
        .then_some(Refusal::WholeVerify)
}

/// Judges a run of tests: the whole workspace when it asks for it, or when
/// it names no crate. What follows `--` is the tests' own.
fn whole_tests(rest: &[&str], command: &str) -> Option<Refusal> {
    let own: Vec<&str> = rest
        .iter()
        .copied()
        .take_while(|word| *word != "--")
        .collect();
    let whole = own
        .iter()
        .any(|word| matches!(*word, "--workspace" | "--all"));
    let named = own.iter().any(|word| {
        word.starts_with("-p")
            || word.starts_with("--package")
            || word.starts_with("--manifest-path")
    });
    (whole || !named).then(|| Refusal::WholeTests(command.to_owned()))
}

#[cfg(test)]
mod tests;
