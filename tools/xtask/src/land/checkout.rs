// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `land` reads of the checkout it runs in, from git, so that the
//! judge is `main`'s and no branch judges itself: that its code is `main`'s
//! tip, and the files at that tip that the judgment reads.
//!
//! The code is every path that builds or starts the program that runs
//! ([`CODE`]): the tool's folder, the workspace's manifest and lock, cargo's
//! configuration, which holds the alias `cargo xtask`, and the toolchain
//! file. `land` refuses to run, as a failed tool, unless git holds `main`'s
//! tip, the working tree equals it at every such path, no untracked file
//! stands under one, and git's index marks none of their entries as assumed
//! unchanged or skipped, which would hide a change from the comparison
//! while cargo builds it. The program that runs must be the checkout's own
//! build: the checkout's `target/` is a folder of its own and no link,
//! cargo's target folder is it, so that no `CARGO_TARGET_DIR` or
//! `build.target-dir` points it at a folder that another checkout builds
//! into, and the running program lies under it, each compared with its
//! links followed and `..` taken out ([`built_here`]). A program put into
//! that folder by hand is not seen.
//! At `main`'s tip it reads [`RULES`], for the check and its app, and the
//! file of code owners in the first of the places that GitHub reads one
//! ([`OWNERS`]); never the working tree's.

use std::path::Path;

use crate::base;
use crate::ci::drift;
use crate::context::Context;
use crate::finding::ToolFailure;
use crate::stages::quoted;
use crate::system::{Invocation, System};

use super::answers::{Check, Owners};
use super::judge::short;

/// Every path whose text builds or starts the program that judges.
pub const CODE: [&str; 5] = [
    "tools/xtask",
    "Cargo.toml",
    "Cargo.lock",
    ".cargo",
    "rust-toolchain.toml",
];

/// The places that GitHub reads a file of code owners from, in the order it
/// reads them: the first that a commit holds is the one.
pub const OWNERS: [&str; 3] = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"];

/// The file that names the check that must succeed, and its app.
pub const RULES: &str = ".github/rules.toml";

/// What these readings read, as a failure of git names it.
const READING: &str = "`main`'s tip";

/// Returns why `land` may not judge from the checkout at `root`, given
/// `main`'s tip as GitHub gives it: git does not hold the tip, or the code
/// differs from it.
///
/// # Errors
///
/// Returns the failure that names the fix: fetch the tip, or run from a
/// checkout at it.
pub fn judged_here(system: &dyn System, root: &Path, tip: &str) -> Result<(), ToolFailure> {
    let switch = "`git fetch origin main` and `git switch --detach origin/main`";
    let commit = format!("{tip}^{{commit}}");
    let held = run(system, root, &["cat-file", "-e", &commit])?;
    if held.0 != Some(0) {
        return Err(ToolFailure::new(
            "xtask",
            &format!(
                "The checkout holds no commit `{}`, which GitHub gives as `main`'s tip.",
                short(tip)
            ),
            &format!("Run {switch}, then run `cargo xtask land` again."),
        ));
    }
    let mut args = vec!["diff", "--quiet", tip, "--"];
    args.extend(CODE);
    let differs = match run(system, root, &args)?.0 {
        Some(0) => false,
        Some(1) => true,
        other => {
            let ended = other.map_or_else(|| "a signal".to_owned(), |code| format!("exit {code}"));
            return Err(ToolFailure::new(
                "git",
                &format!(
                    "`git diff --quiet` ended with {ended} while it compared the checkout with `main`'s tip."
                ),
                "Run `git status` in the checkout, mend what it reports, and run `cargo xtask land` again.",
            ));
        }
    };
    let mut args = vec!["ls-files", "--others", "--exclude-standard", "-z", "--"];
    args.extend(CODE);
    let listed = run(system, root, &args)?.1;
    let untracked: Vec<&str> = listed.split('\0').filter(|path| !path.is_empty()).collect();
    let mut args = vec!["ls-files", "-v", "-z", "--"];
    args.extend(CODE);
    let tagged = run(system, root, &args)?.1;
    let flagged = hidden(&tagged);
    if !differs && untracked.is_empty() && flagged.is_empty() {
        return Ok(());
    }
    let mut said = Vec::new();
    if differs {
        said.push(" Git finds it changed.".to_owned());
    }
    if !untracked.is_empty() {
        said.push(format!(" Untracked there: {}.", quoted(&untracked)));
    }
    if !flagged.is_empty() {
        said.push(format!(
            " Marked in git's index as assumed unchanged or skipped there, so that a change of theirs is not compared: {}.",
            quoted(&flagged)
        ));
    }
    let beside = said.concat();
    Err(ToolFailure::new(
        "xtask",
        &format!(
            "The checkout's code under {} cannot be shown to be `main`'s tip `{}`, and `land` judges by `main`'s code alone.{beside}",
            quoted(&CODE),
            short(tip)
        ),
        &format!(
            "Run `cargo xtask land` from a checkout at `main`'s tip with nothing changed or untracked under those paths: {switch}."
        ),
    ))
}

/// Returns each path of `git ls-files -v -z` whose tag marks it as assumed
/// unchanged, a letter in lowercase, or as skipped in the working tree,
/// `S`.
fn hidden(tagged: &str) -> Vec<&str> {
    tagged
        .split('\0')
        .filter_map(|entry| entry.split_once(' '))
        .filter(|(tag, _)| {
            tag.chars()
                .any(|mark| mark.is_ascii_lowercase() || mark == 'S')
        })
        .map(|(_, path)| path)
        .collect()
}

/// Returns why the program that runs is not this checkout's own build: the
/// checkout's `target/` is a link, cargo's target folder, as `context` read
/// it from cargo, is not that folder, or the running program does not lie
/// under it, each with its links followed.
///
/// # Errors
///
/// Returns the failure that names the fix.
pub fn built_here(system: &dyn System, context: &Context) -> Result<(), ToolFailure> {
    let own = context.root.join("target");
    let fix = "Unset `CARGO_TARGET_DIR` and any `build.target-dir` of cargo's configuration, make the checkout's `target/` a folder of its own, and run `cargo xtask land` in the checkout, so that it builds into that folder and runs from it.";
    if system.is_link(&own) {
        return Err(ToolFailure::new(
            "xtask",
            &format!(
                "The checkout's `{}` is a link, so the program in it may be another checkout's build.",
                own.display()
            ),
            fix,
        ));
    }
    let unsaid = |why: String| {
        ToolFailure::new(
            "xtask",
            &format!("The machine cannot say which program runs, or where its build lies: {why}"),
            "Run `cargo xtask land` in the checkout, through cargo.",
        )
    };
    let folder = system.canonical(&own).map_err(unsaid)?;
    let target = system.canonical(&context.target).map_err(unsaid)?;
    if target != folder {
        return Err(ToolFailure::new(
            "xtask",
            &format!(
                "Cargo builds this checkout into `{}`, and not into its own `{}`, so the program that runs may be another checkout's build.",
                target.display(),
                folder.display()
            ),
            fix,
        ));
    }
    let running = system.executable().map_err(unsaid)?;
    let running = system.canonical(&running).map_err(unsaid)?;
    if running.starts_with(&folder) {
        return Ok(());
    }
    Err(ToolFailure::new(
        "xtask",
        &format!(
            "The program that runs, `{}`, does not lie under the checkout's own `{}`.",
            running.display(),
            folder.display()
        ),
        fix,
    ))
}

/// Returns the check that must succeed, and the file of code owners, as
/// `main`'s tip `tip` holds them.
///
/// # Errors
///
/// Returns the failure of git, or of a tip that holds no [`RULES`] that
/// can be read.
pub fn at_tip(
    system: &dyn System,
    root: &Path,
    tip: &str,
) -> Result<(Check, Option<Owners>), ToolFailure> {
    let mut paths = vec![RULES];
    paths.extend(OWNERS);
    let texts = base::texts(system, root, tip, &paths, READING)?;
    let text_of = |path: &str| {
        texts
            .iter()
            .find(|(held, _)| held == path)
            .map(|(_, text)| text.clone())
    };
    let unread = |why: &str| {
        ToolFailure::new(
            "xtask",
            &format!(
                "The file `{RULES}` at `main`'s tip `{}` cannot be read: {why}",
                short(tip)
            ),
            &format!(
                "Mend `{RULES}` on `main`, so that it states `check` and `check-app` under `[held]`."
            ),
        )
    };
    let rules = text_of(RULES).ok_or_else(|| unread("the tip holds no such file."))?;
    let expected = drift::expected(&rules).map_err(|why| unread(&why))?;
    let owners = OWNERS.iter().find_map(|path| {
        text_of(path).map(|text| Owners {
            path: (*path).to_owned(),
            text,
        })
    });
    Ok((
        Check {
            name: expected.check,
            app: expected.check_app,
        },
        owners,
    ))
}

/// Runs git with `args` in `root`, and returns how it exited and what it
/// printed.
fn run(
    system: &dyn System,
    root: &Path,
    args: &[&str],
) -> Result<(Option<i32>, String), ToolFailure> {
    system
        .run(&Invocation::new("git", args, root))
        .map(|output| (output.code, output.stdout))
        .map_err(|_| {
            ToolFailure::new(
                "git",
                "The program `git` could not start, and `land` reads `main`'s tip through it.",
                "Install git, and put it on `PATH`.",
            )
        })
}
