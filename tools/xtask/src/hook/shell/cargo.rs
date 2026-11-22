// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cargo commands that run a whole tier: `verify --all` through the
//! tool, and a run of tests that asks for the workspace or names no crate,
//! by cargo's own command or behind a subcommand that runs it, by its shape
//! ([`WRAPPING`]).
//!
//! After such a subcommand the command is the first word that is neither
//! its option nor an option's value: `test`, in `cargo hack --depth 2 test`.
//! An option that the shape does not list is read as one that takes no
//! value. After `nextest`, its own options stand before its subcommand,
//! read by their own lists ([`NEXTEST_VALUED`], [`NEXTEST_FLAGS`]); one that
//! neither knows makes the line a run of every test where a later word,
//! before `--`, is `run` or `r`. `cargo llvm-cov` with no command after it
//! runs the tests itself, and is judged as a run of them; `report`, `clean`
//! and `show-env` after it run none.
//!
//! A run names a crate with `-p` or `--package` and a name that holds no
//! character of a pattern, since cargo takes `*`, `?` and `[` there for
//! every crate that matches; or with `--manifest-path` and a manifest in a
//! folder below the one the command runs in, since the manifest of the top
//! names no crate. It names its crates only when every name after `-p` or
//! `--package` is such a name: one pattern beside a named crate runs every
//! crate that matches. A run that only prints its help or its version goes
//! ahead, as [`PRINTS`] says.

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

/// The options with which a command of cargo, or a subcommand that runs
/// one, only prints its help or its version and runs nothing. They let a
/// run go only where the words after its command, the subcommand of the
/// table or the command of cargo after it, are these and nothing else:
/// elsewhere one may be an option's value, as in `--features -h`, and it
/// names nothing, so that the run is judged by its other words.
pub(super) const PRINTS: [&str; 4] = ["--help", "-h", "--version", "-V"];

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
            None if runs && prints_alone(words) => return None,
            None if runs => return whole_tests(after, &names.join(" ")),
            None => return None,
        }
    }
    let (tests, tail) = match word {
        "test" | "t" => ("test", words),
        "nextest" if runs => ("nextest", words),
        "nextest" => match nextest(words) {
            Nextest::Runs(tail) => ("nextest run", tail),
            Nextest::Unread(rest)
                if rest
                    .iter()
                    .take_while(|word| **word != "--")
                    .any(|word| matches!(*word, "run" | "r")) =>
            {
                return Some(Refusal::WholeTests(format!(
                    "{} nextest run",
                    names.join(" ")
                )));
            }
            Nextest::Unread(_) | Nextest::Other => return None,
        },
        _ => return None,
    };
    if prints_alone(tail) {
        return None;
    }
    whole_tests(after, &format!("{} {tests}", names.join(" ")))
}

/// The options of nextest itself, before its subcommand, that take the
/// next word as their value, as `cargo nextest --help` lists them; each
/// takes it joined too, after `=`, and `-P` with nothing between.
pub(super) const NEXTEST_VALUED: [&str; 7] = [
    "--color",
    "--manifest-path",
    "--config-file",
    "--user-config-file",
    "--tool-config-file",
    "-P",
    "--profile",
];

/// The options of nextest itself, before its subcommand, that take no
/// value, as `cargo nextest --help` lists them.
pub(super) const NEXTEST_FLAGS: [&str; 8] = [
    "--no-pager",
    "-v",
    "--verbose",
    "--override-version-check",
    "-h",
    "--help",
    "-V",
    "--version",
];

/// Says what the words after `nextest` run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nextest<'a> {
    /// Its subcommand is `run` or `r`; the words are those after it.
    Runs(&'a [&'a str]),
    /// Its subcommand is another, or it has none.
    Other,
    /// An option that neither list knows stands before any subcommand, so
    /// that the subcommand cannot be told; the words are those from it on.
    Unread(&'a [&'a str]),
}

/// Reads the words after `nextest` as cargo's are read: its own options,
/// with the values of [`NEXTEST_VALUED`], and then its subcommand.
fn nextest<'a>(words: &'a [&'a str]) -> Nextest<'a> {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        let joined = word
            .split_once('=')
            .is_some_and(|(name, _)| NEXTEST_VALUED.contains(&name))
            || (word.starts_with("-P") && word.len() > 2);
        if NEXTEST_VALUED.contains(word) {
            at += 2;
        } else if joined || NEXTEST_FLAGS.contains(word) {
            at += 1;
        } else if word.starts_with('-') {
            return Nextest::Unread(words.get(at..).unwrap_or_default());
        } else if matches!(*word, "run" | "r") {
            return Nextest::Runs(words.get(at + 1..).unwrap_or_default());
        } else {
            return Nextest::Other;
        }
    }
    Nextest::Other
}

/// Whether `words`, those after a run's command, are options of [`PRINTS`]
/// and nothing else.
fn prints_alone(words: &[&str]) -> bool {
    !words.is_empty() && words.iter().all(|word| PRINTS.contains(word))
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
/// whole workspace when they ask for it, or when they do not name the run's
/// crates. What follows `--` is the tests' own.
fn whole_tests(rest: &[&str], command: &str) -> Option<Refusal> {
    let own: Vec<&str> = rest
        .iter()
        .copied()
        .take_while(|word| *word != "--")
        .collect();
    let whole = own
        .iter()
        .any(|word| matches!(*word, "--workspace" | "--all"));
    let each: Vec<Names> = own
        .iter()
        .enumerate()
        .map(|(at, word)| names(word, own.get(at + 1).copied()))
        .collect();
    let named = each.contains(&Names::Crate) && !each.contains(&Names::Unnamed);
    (whole || !named).then(|| Refusal::WholeTests(command.to_owned()))
}

/// Says what a word names of the crates of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Names {
    /// Nothing: the word is no option that names a crate, or a manifest that
    /// names none.
    Nothing,
    /// One crate: `-p` or `--package` with a name, or `--manifest-path` with
    /// a manifest below the top.
    Crate,
    /// No one crate: `-p` or `--package` with no name, or with a pattern.
    Unnamed,
}

/// Returns what `word` names, with `next` as the word after it: the name
/// or the manifest is the next word, or joined to the option.
fn names(word: &str, next: Option<&str>) -> Names {
    let by_name = |name: Option<&str>| {
        if name.is_some_and(is_a_name) {
            Names::Crate
        } else {
            Names::Unnamed
        }
    };
    let by_manifest = |path: Option<&str>| {
        if path.is_some_and(is_below_the_top) {
            Names::Crate
        } else {
            Names::Nothing
        }
    };
    match word {
        "-p" | "--package" => by_name(next),
        "--manifest-path" => by_manifest(next),
        _ => {
            if let Some(path) = word.strip_prefix("--manifest-path=") {
                by_manifest(Some(path))
            } else if let Some(name) = ["--package=", "-p=", "-p"]
                .iter()
                .find_map(|option| word.strip_prefix(option))
            {
                by_name(Some(name))
            } else {
                Names::Nothing
            }
        }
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
