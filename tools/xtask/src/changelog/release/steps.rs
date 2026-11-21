// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a release writes, in order, and how a run that fails says what it
//! left.
//!
//! A release is begun on a tree whose release data, manifests and lock
//! files are as its commit holds them ([`differing`]): so a run after one
//! that stopped half-way is refused, and no file is gathered twice.
//!
//! Then the run writes ([`prepare`]): the version's entry; the removal of
//! each file that it gathered; `CHANGELOG.md`, by the writer that `cargo
//! xtask gen` runs; and each file that states a number, with the product's
//! version and N raised. Where a number was raised it brings the two lock
//! files in line, by starting cargo and uv. It ends by asking each of them
//! whether its lock file is in line, so that a run which exits 0 leaves a
//! tree that builds.
//!
//! A step that fails is the command's own failure. Its message names every
//! path that the run wrote or removed before it, and its fix gives the
//! commands that restore the tree: one for what the commit holds, one for
//! what it does not.

use crate::changed::git;
use crate::changelog::form;
use crate::changelog::release::entry::{self, Entry};
use crate::changelog::release::numbers::Numbers;
use crate::changelog::release::program::LINT;
use crate::changelog::release::{FOLDER, PAGE, page};
use crate::ci::Printed;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::stages::python::{MEMBER, PROJECT};
use crate::stages::{cargo, quoted};
use crate::system::{Invocation, System};

/// The variable that the tree's cargo configuration sets for every program
/// that cargo starts, under `[env]` of `.cargo/config.toml`: the programs
/// that a release starts run without it.
const CONFIGURED: &str = "PYO3_CONFIG_FILE";

/// The lock file of the Rust workspace, from the root.
const CARGO_LOCK: &str = "Cargo.lock";

/// The lock file of the Python member, from its folder.
const UV_LOCK: &str = "uv.lock";

/// What git is asked for before a release, as a failure of git names it.
const READING: &str = "whether the tree is as its commit holds it";

/// Returns the finding that refuses a release on a tree that differs from
/// its commit, where it does: under `releases/` or `changes/`, in
/// `CHANGELOG.md`, in a file that states a number, or in a lock file.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot be asked.
pub fn differing(
    context: &Context,
    system: &dyn System,
    numbers: &Numbers,
) -> Result<Option<Finding>, ToolFailure> {
    let lock = format!("{MEMBER}/{UV_LOCK}");
    let mut args = vec![
        "status",
        "--porcelain",
        "--no-renames",
        "--untracked-files=all",
        "-z",
        "--",
        FOLDER,
        form::FOLDER,
        PAGE,
        CARGO_LOCK,
        lock.as_str(),
    ];
    args.extend(numbers.paths());
    let printed = git(system, &context.root, &args, READING)?.stdout;
    let paths: Vec<&str> = printed
        .split('\0')
        .filter_map(|one| one.get(3..))
        .filter(|path| !path.is_empty())
        .collect();
    let Some(first) = paths.first() else {
        return Ok(None);
    };
    Ok(Some(Finding::new(
        LINT,
        first,
        1,
        &format!(
            "The tree differs from its commit at {}, and a release is begun on a tree whose release data, manifests and lock files are as the commit holds them.",
            quoted(&paths)
        ),
        "Commit these paths, or restore them to the commit, before the release is prepared; a run that failed says in its own fix how to restore what it left.",
    )))
}

/// Holds what a run did to the tree so far.
#[derive(Default)]
struct Done {
    /// Each path written or removed that the commit holds.
    held: Vec<String>,
    /// Each path written that the commit does not hold.
    added: Vec<String>,
}

impl Done {
    /// Returns the failure of the command for `what` that happened, with
    /// what the run did before it and the commands that undo it.
    fn failed(&self, what: &str) -> Outcome {
        let did: Vec<&String> = self.held.iter().chain(&self.added).collect();
        let before = if did.is_empty() {
            "Before it the run wrote and removed nothing.".to_owned()
        } else {
            format!("Before it the run wrote or removed {}.", quoted(&did))
        };
        let mut commands = Vec::new();
        if !self.held.is_empty() {
            commands.push(format!("`git checkout HEAD -- {}`", self.held.join(" ")));
        }
        if !self.added.is_empty() {
            commands.push(format!("`git clean -f -- {}`", self.added.join(" ")));
        }
        let fix = if commands.is_empty() {
            "Mend what the message names; the tree is as its commit holds it.".to_owned()
        } else {
            format!(
                "Restore the tree with {}: it is then as its commit holds it. Mend what the message names before a release is prepared from that tree.",
                commands.join(" and ")
            )
        };
        Outcome::failed(ToolFailure::new(LINT, &format!("{what} {before}"), &fix))
    }

    /// Starts `invocation`, which rewrites or reads `lock`, and fails the
    /// command when it does not end with code 0.
    fn start(
        &mut self,
        system: &dyn System,
        invocation: &Invocation,
        lock: Option<&str>,
    ) -> Result<(), Outcome> {
        if let Some(lock) = lock {
            self.held.push(lock.to_owned());
        }
        let shown = invocation.shown();
        match system.run(invocation) {
            Ok(output) if output.succeeded() => Ok(()),
            Ok(output) => Err(self.failed(&format!(
                "`{shown}` did not end with code 0. It printed: {}",
                crate::finding::sentence(&output.last_words())
            ))),
            Err(_) => Err(self.failed(&format!("`{shown}` could not be started."))),
        }
    }
}

impl Done {
    /// Brings the two lock files in line where the release rewrote a file
    /// of `raised`, and then asks cargo, and uv where `numbers` names the
    /// Python member's project, whether each lock file is in line.
    fn locks(
        &mut self,
        context: &Context,
        system: &dyn System,
        numbers: &Numbers,
        raised: &[(String, String)],
    ) -> Result<(), Outcome> {
        let python = numbers
            .paths()
            .contains(&format!("{MEMBER}/{PROJECT}").as_str());
        let member = context.root.join(MEMBER);
        let lock = format!("{MEMBER}/{UV_LOCK}");
        if !raised.is_empty() {
            let update = cargo(context, &["update", "--workspace"]).without_env(CONFIGURED);
            self.start(system, &update, Some(CARGO_LOCK))?;
            if python {
                let relock = Invocation::new("uv", &["lock"], &member);
                self.start(system, &relock, Some(&lock))?;
            }
        }
        let locked = cargo(context, &["metadata", "--locked", "--format-version", "1"])
            .without_env(CONFIGURED);
        self.start(system, &locked, None)?;
        if python {
            let check = Invocation::new("uv", &["lock", "--check"], &member);
            self.start(system, &check, None)?;
        }
        Ok(())
    }
}

/// Writes the release of `entry` into the tree of `context`: the entry,
/// the removal of each file of `waiting`, `CHANGELOG.md` from `entries` and
/// the entry, and each file of `numbers` with the numbers raised; brings
/// the lock files in line where a number was raised; and asks cargo and uv
/// whether each lock file is in line. Returns the entry as the one line to
/// print, with a note of what was done.
///
/// # Errors
///
/// Returns the command's failure for the first step that fails, with what
/// was written and removed before it and the commands that restore the
/// tree.
pub fn prepare(
    context: &Context,
    system: &dyn System,
    numbers: &Numbers,
    entries: &[Entry],
    entry: &Entry,
    waiting: &[&str],
) -> Result<Printed, Outcome> {
    let root = &context.root;
    let mut done = Done::default();
    let kept = format!("{FOLDER}/{}.toml", entry.version);
    if let Err(why) = system.write(&root.join(&kept), &entry::written(entry)) {
        return Err(done.failed(&format!("`{kept}` could not be written: {why}.")));
    }
    done.added.push(kept.clone());
    for path in waiting {
        if let Err(why) = system.remove(&root.join(path)) {
            return Err(done.failed(&format!("`{path}` could not be removed: {why}.")));
        }
        done.held.push((*path).to_owned());
    }
    let mut all = entries.to_vec();
    all.push(entry.clone());
    if let Err(why) = page::write(root, system, &all) {
        return Err(done.failed(&crate::finding::sentence(&why)));
    }
    if entries.is_empty() {
        done.added.push(PAGE.to_owned());
    } else {
        done.held.push(PAGE.to_owned());
    }
    let raised = numbers.raised(entry.version);
    for (path, text) in &raised {
        if let Err(why) = system.write(&root.join(path), text) {
            return Err(done.failed(&format!("`{path}` could not be written: {why}.")));
        }
        done.held.push(path.clone());
    }
    done.locks(context, system, numbers, &raised)?;
    let program = if raised.is_empty() {
        format!(
            "left the program at `{}`, as `{}` states it",
            entry.version, numbers.home
        )
    } else {
        format!(
            "raised the program from `{}` to `{}` in {} file(s)",
            numbers.product,
            entry.version,
            raised.len()
        )
    };
    Ok(Printed {
        lines: vec![entry::json(entry)],
        notes: vec![format!(
            "`release` gathered {} file(s) of `changes/` into `{kept}` for {}, wrote `{PAGE}`, {program}, and found the lock files in line.",
            waiting.len(),
            entry.day
        )],
        commands: Vec::new(),
    })
}
