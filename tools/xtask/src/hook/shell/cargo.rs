// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cargo commands that run a whole tier: `verify --all` through the
//! tool, and a run of tests that asks for the workspace or names no crate.

use crate::hook::shell::Refusal;

/// Judges a cargo command: the words after `cargo`.
pub(super) fn judge(rest: &[&str]) -> Option<Refusal> {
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
        "run" if runs_the_tool(&rest) => whole_verify(&rest),
        "test" | "t" => whole_tests(&rest, "cargo test"),
        "nextest" if matches!(rest.first(), Some(&("run" | "r"))) => {
            whole_tests(&rest, "cargo nextest run")
        }
        _ => None,
    }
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
