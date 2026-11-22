// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `land` reads of the checkout it runs in, from git, so that the
//! judge is `main`'s and no branch judges itself: that its code is `main`'s
//! tip, and the files at that tip that the judgment reads.
//!
//! The code is every path that builds or starts the program that runs
//! ([`CODE`]): the tool's folder, the workspace's manifest and lock, cargo's
//! configuration, which holds the alias `cargo xtask`, and the toolchain
//! file. `land` refuses to run, as a failed tool, unless git holds `main`'s
//! tip, the working tree equals it at every such path, and no untracked
//! file stands under one. At that tip it reads [`RULES`], for the check
//! and its app, and the file of code owners in the first of the places that
//! GitHub reads one ([`OWNERS`]); never the working tree's.

use std::path::Path;

use crate::base;
use crate::ci::drift;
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
    if !differs && untracked.is_empty() {
        return Ok(());
    }
    let beside = if untracked.is_empty() {
        String::new()
    } else {
        format!(" Untracked there: {}.", quoted(&untracked))
    };
    Err(ToolFailure::new(
        "xtask",
        &format!(
            "The checkout's code differs from `main`'s tip `{}` under {}, and `land` judges by `main`'s code alone.{beside}",
            short(tip),
            quoted(&CODE)
        ),
        &format!(
            "Run `cargo xtask land` from a checkout at `main`'s tip with nothing changed or untracked under those paths: {switch}."
        ),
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
