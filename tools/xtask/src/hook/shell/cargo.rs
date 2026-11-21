// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cargo commands that run a whole tier: `verify --all` through the
//! tool, and a run of tests that asks for the workspace or names no crate,
//! by cargo's own command or behind a subcommand that runs it, by its shape
//! ([`WRAPPING`]).
//!
//! After such a subcommand the command is the first word that is neither
//! its option nor an option's value: `test`, in `cargo hack --depth 2 test`.
//! An option that the shape does not list is read as one that takes no
//! value. `cargo llvm-cov` with no command after it runs the tests itself,
//! and is judged as a run of them; `report`, `clean` and `show-env` after it
//! run none.
//!
//! A run names a crate with `-p` or `--package` and a name that holds no
//! character of a pattern, since cargo takes `*`, `?` and `[` there for
//! every crate that matches; or with `--manifest-path` and a manifest in a
//! folder below the one the command runs in, since the manifest of the top
//! names no crate.

use crate::hook::shell::Refusal;

/// Holds the shape of one subcommand of cargo that runs another of cargo's
/// commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Wrapping {
    /// The subcommand.
    pub(super) name: &'static str,
    /// Its options that take the next word as their value.
    pub(super) valued: &'static [&'static str],
    /// Whether it runs the tests by itself: with no command after it, and
    /// by `nextest` with no `run`.
    pub(super) runs: bool,
}

/// The subcommands of cargo that run another of its commands, by name.
pub(super) const WRAPPING: [Wrapping; 5] = [
    Wrapping {
        name: "careful",
        valued: &[],
        runs: false,
    },
    Wrapping {
        name: "hack",
        valued: &[
            "-p",
            "--package",
            "--exclude",
            "--manifest-path",
            "-F",
            "--features",
            "--skip",
            "--exclude-features",
            "--include-features",
            "--depth",
            "--group-features",
            "--mutually-exclusive-features",
            "--at-least-one-of",
            "--version-range",
            "--version-step",
            "--partition",
            "--log-group",
        ],
        runs: false,
    },
    Wrapping {
        name: "insta",
        valued: &["--color"],
        runs: false,
    },
    Wrapping {
        name: "llvm-cov",
        valued: &[
            "-p",
            "--package",
            "--exclude",
            "--exclude-from-test",
            "--exclude-from-report",
            "--manifest-path",
            "-F",
            "--features",
            "--output-path",
            "--output-dir",
            "--failure-mode",
            "--ignore-filename-regex",
            "--fail-under-functions",
            "--fail-under-lines",
            "--fail-under-regions",
            "--fail-uncovered-functions",
            "--fail-uncovered-lines",
            "--fail-uncovered-regions",
            "--dep-coverage",
            "-j",
            "--jobs",
            "--profile",
            "--cargo-profile",
            "--target",
            "--color",
            "--config",
            "-Z",
        ],
        runs: true,
    },
    Wrapping {
        name: "miri",
        valued: &[],
        runs: false,
    },
];

/// The options of cargo itself that take the next word as their value.
const VALUED: [&str; 4] = ["--config", "--color", "-C", "-Z"];

/// Judges a cargo command: the words after `cargo`.
pub(super) fn judge(rest: &[&str]) -> Option<Refusal> {
    let (first, after) = command(rest, &VALUED)?;
    match first {
        "xtask" => return whole_verify(after),
        "run" if runs_the_tool(after) => return whole_verify(after),
        _ => {}
    }
    let (mut word, mut words) = (first, after);
    let mut names = vec!["cargo"];
    let mut runs = false;
    while let Some(wrapping) = WRAPPING.iter().find(|wrapping| wrapping.name == word) {
        names.push(wrapping.name);
        runs = wrapping.runs;
        match command(words, wrapping.valued) {
            Some(next) => (word, words) = next,
            None if runs => return whole_tests(after, &names.join(" ")),
            None => return None,
        }
    }
    let tests = match word {
        "test" | "t" => "test",
        "nextest" if runs => "nextest",
        "nextest" if matches!(words.first(), Some(&("run" | "r"))) => "nextest run",
        _ => return None,
    };
    whole_tests(after, &format!("{} {tests}", names.join(" ")))
}

/// Returns the first word of `words` that is neither an option nor the
/// value of one of the options `valued`, and the words after it.
fn command<'a>(words: &'a [&'a str], valued: &[&str]) -> Option<(&'a str, &'a [&'a str])> {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        if valued.contains(word) {
            at += 2;
        } else if word.starts_with(['-', '+']) {
            at += 1;
        } else {
            return Some((*word, words.get(at + 1..).unwrap_or_default()));
        }
    }
    None
}

/// Whether `cargo run` is given the tool, as a crate with `-p` or
/// `--package` or as a program with `--bin`.
fn runs_the_tool(rest: &[&str]) -> bool {
    rest.windows(2).any(|pair| {
        matches!(pair, [option, name] if matches!(*option, "-p" | "--package" | "--bin") && *name == "xtask")
    }) || rest.iter().any(|word| {
        ["--package=", "--bin=", "-p"]
            .iter()
            .any(|option| word.strip_prefix(*option) == Some("xtask"))
    })
}

/// Judges the words given to the tool: `verify` with `--all` after it.
pub(super) fn whole_verify(rest: &[&str]) -> Option<Refusal> {
    let at = rest.iter().position(|word| *word == "verify")?;
    rest.get(at..)
        .unwrap_or_default()
        .contains(&"--all")
        .then_some(Refusal::WholeVerify)
}

/// Judges a run of tests, by the words after cargo's first command: the
/// whole workspace when they ask for it, or when they name no crate. What
/// follows `--` is the tests' own.
fn whole_tests(rest: &[&str], command: &str) -> Option<Refusal> {
    let own: Vec<&str> = rest
        .iter()
        .copied()
        .take_while(|word| *word != "--")
        .collect();
    let whole = own
        .iter()
        .any(|word| matches!(*word, "--workspace" | "--all"));
    let named = own
        .iter()
        .enumerate()
        .any(|(at, word)| names_a_crate(word, own.get(at + 1).copied()));
    (whole || !named).then(|| Refusal::WholeTests(command.to_owned()))
}

/// Whether `word` names a crate, with `next` as the word after it: `-p` or
/// `--package` with a name, or `--manifest-path` with a manifest below the
/// top, as the next word or joined to the option.
fn names_a_crate(word: &str, next: Option<&str>) -> bool {
    match word {
        "-p" | "--package" => next.is_some_and(is_a_name),
        "--manifest-path" => next.is_some_and(is_below_the_top),
        _ => word.strip_prefix("--manifest-path=").map_or_else(
            || {
                ["--package=", "-p=", "-p"]
                    .iter()
                    .find_map(|option| word.strip_prefix(option))
                    .is_some_and(is_a_name)
            },
            is_below_the_top,
        ),
    }
}

/// Whether `name` is one crate's name: not empty, no option, and with no
/// character of a pattern, which cargo would take for every crate that
/// matches.
fn is_a_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && !name.contains(['*', '?', '['])
}

/// Whether `path` is a manifest in a folder below the one the command runs
/// in: a relative path that ends in `Cargo.toml`, with a folder before it
/// and no `..` among its parts. The manifest of the top names no crate, and
/// a path that may lead there is taken for it.
fn is_below_the_top(path: &str) -> bool {
    let mut parts: Vec<&str> = path
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    !path.starts_with('/')
        && parts.pop() == Some("Cargo.toml")
        && !parts.is_empty()
        && !parts.contains(&"..")
}
