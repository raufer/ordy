// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` of `verify`: a change that touches the folder of a
//! generator that judges one ([`Generator::judges`]) is judged against the
//! folder before the change, by that generator itself, so that a break
//! written into the sources and the committed file alike is `OUT-003`,
//! wherever the file stands. The folder before the change is the folder as
//! the commit that the change is measured from holds it: where the branch
//! parted from its base, which is the base's tip for a branch that holds
//! it, as every change that lands does.
//!
//! The stage reads every file of that folder from git, writes each under
//! the target directory, and runs the generator as `gen` does, with
//! `--against <the folder before the change> <the folder>`. The generator
//! pairs the schemas of the two folders by the format that each states, its
//! `$id`, wherever it stands, and each `break` line that it prints is
//! `OUT-003` at the file, with the generator's mend: a format published
//! before the change that the change no longer publishes is one too, at
//! the file that stated it; a format that only the change publishes, as a
//! next version beside the one before, is held to nothing. A format whose
//! removal the change declares, with a waiting file of the kind `removed`
//! that it adds under `changes/`, that breaks and names the format's
//! surface, is given to the generator with `--retired`, and its loss is no
//! break: the stage reads the waiting file, never the change's words. Two
//! files of the folder that state one format are the stage's own finding,
//! `[schemas]`, at the second. A generator that does not build judges
//! nothing, and is a failed tool beside the compiler's findings.
//!
//! The crate that holds the schemas is run as any program of the workspace
//! is, so that the tool depends on nothing of it. Where no base is known,
//! as outside a git repository, the stage judges nothing. Where the base
//! holds no release, and where the commit that the change is measured from
//! holds no file in the folder, the stage compares no schema, and still
//! judges the folder's own files for `[schemas]`, which neither has a say
//! in.
//!
//! A format is promised from the first release on: before it no reader of a
//! format exists, so no change to a committed schema breaks one. Whether a
//! reader exists is a fact of the base as it is named, at its tip, and not
//! of the commit that the change is measured from: a branch that parted
//! before the first release is judged once its base is released. So the
//! stage lists what the base holds at `releases` before it compares a
//! folder, in one listing that reads no file, and compares nothing where
//! the base holds no release; its note says which of two it met. One is a
//! base that holds nothing there, no file of that name and no folder. The
//! other is a folder whose every name is one that the changelog calls no
//! entry, since it opens with `.` ([`history::is_entry`]), as a file that
//! keeps an empty folder does: the lints of the changelog let a tree stand
//! so, and the two parts agree by the one predicate. Anything else there
//! is taken for a release, a file named `releases` too, so that what is
//! not known is never read as no release: what a file there is, is for the
//! lints of the changelog to judge (`CHANGE-003`). A base that git cannot
//! list is a failed tool.
//!
//! On a branch that parted before its base was released, a finding is of
//! the branch's own change: the stage compares with the schema where the
//! branch parted, so it reports no break that the branch did not make. A
//! break that only merging the base would make is seen once the branch
//! holds the base's tip, which is what lands.

use std::sync::OnceLock;

use serde_json::Value;

use crate::base;
use crate::changed::{Change, Changed, git};
use crate::changelog::form;
use crate::changelog::release::{entry, history};
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::r#gen::report;
use crate::r#gen::{GENERATORS, Generator};
use crate::stage::{Decision, Kind, Stage};
use crate::system::System;

/// The id of a fault of the folder itself: two files that state one format.
pub const OWN: &str = "schemas";

/// What this stage reads from git, as a failure of git names it.
const READING: &str = "the base's committed schemas";

/// What this stage lists from git to learn whether a release was made, as
/// a failure of git names it.
const RELEASES: &str = "what the base holds at `releases`";

/// Names what the base holds at `releases`, as far as the stage asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// What may be a release: a file of that name, or a name under the
    /// folder where an entry lies.
    Release,
    /// Nothing: no file of that name, and no folder.
    Nothing,
    /// A folder whose every name is one that the changelog calls no entry,
    /// since it opens with `.`.
    NoEntry,
}

impl Stands {
    /// Returns the sentence that the note adds where this holds the
    /// comparison back, of the base named `base`; none for what may be a
    /// release.
    fn uncompared(self, base: &str) -> Option<String> {
        let holds = match self {
            Self::Release => return None,
            Self::Nothing => format!("holds nothing at `{}`", entry::FOLDER),
            Self::NoEntry => format!(
                "holds at `{}` only names that open with `.`, none of them a release entry",
                entry::FOLDER
            ),
        };
        Some(format!(
            "It compared no schema with the one before the change: the base `{base}` {holds}, and before the first release no reader of a format exists."
        ))
    }
}

/// The stage that judges a change to a committed schema against the one
/// before the change.
#[derive(Debug, Default)]
pub struct Schemas {
    /// What the note adds, once a run has found that the base holds no
    /// release: that no schema was compared, and why.
    uncompared: OnceLock<String>,
}

impl Stage for Schemas {
    fn name(&self) -> &'static str {
        "schemas"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        if judged(GENERATORS).any(|(_, folder)| context.change.touches(folder)) {
            Decision::Run
        } else {
            Decision::Skip(context.change.untouched("no committed schema"))
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let (outcome, uncompared) = run(GENERATORS, context, system);
        if let Some(why) = uncompared {
            self.uncompared.get_or_init(|| why);
        }
        outcome
    }

    fn detail(&self, _context: &Context) -> Option<String> {
        self.uncompared.get().cloned()
    }
}

/// Returns each generator of `generators` that judges a folder, with it.
fn judged(generators: &[Generator]) -> impl Iterator<Item = (&Generator, &'static str)> {
    generators
        .iter()
        .filter_map(|generator| generator.judges.map(|folder| (generator, folder)))
}

/// Judges each folder of each generator of `generators` that judges one,
/// where the change touches it: the folder's own files, and, once the base
/// holds what may be a release, the folder against the one that the commit
/// measured from holds. A change that touches such a folder asks the base
/// first.
///
/// Returns what it found, and the sentence that the note adds where no
/// schema was compared, since the base holds no release.
#[must_use]
pub fn run(
    generators: &[Generator],
    context: &Context,
    system: &dyn System,
) -> (Outcome, Option<String>) {
    let Change::Known { base, from, paths } = context.against() else {
        return (Outcome::default(), None);
    };
    let touched = |folder: &str| paths.iter().any(|changed| changed.path.starts_with(folder));
    let mut uncompared = None;
    if judged(generators).any(|(_, folder)| touched(folder)) {
        match stands(base, context, system) {
            Ok(stands) => uncompared = stands.uncompared(base),
            Err(failed) => return (Outcome::failed(failed), None),
        }
    }
    let retired = match retired(paths, from, context, system) {
        Ok(retired) => retired,
        Err(failed) => return (Outcome::failed(failed), None),
    };
    let mut outcome = Outcome::default();
    for (generator, folder) in judged(generators) {
        if touched(folder) {
            if uncompared.is_none() {
                outcome.absorb(judge(
                    generator,
                    generators,
                    (folder, from, &retired),
                    context,
                    system,
                ));
            }
            outcome.absorb(Outcome::found(claimed_twice(folder, context, system)));
        }
    }
    outcome.settle();
    (outcome, uncompared)
}

/// Returns what `base`, the base as it is named, holds at `releases` at
/// its tip. The listing is the stage's own: the one name and every name
/// under it, a folder's too, and nothing there is read. A file of that
/// name, which the listing names alone, may be a release; so may a folder
/// that holds a name where an entry lies, by the changelog's own
/// [`history::is_entry`], which is any name directly under it that does
/// not open with `.`, be it a file, a folder or a link.
///
/// # Errors
///
/// Returns a failure of git when it cannot list the base.
fn stands(base: &str, context: &Context, system: &dyn System) -> Result<Stands, ToolFailure> {
    let listed = git(
        system,
        &context.root,
        &[
            "ls-tree",
            "-z",
            "-r",
            "-t",
            "--name-only",
            base,
            "--",
            entry::FOLDER,
        ],
        RELEASES,
    )?;
    let names: Vec<&str> = listed
        .stdout
        .split('\0')
        .filter(|name| !name.is_empty())
        .collect();
    if names.is_empty() {
        return Ok(Stands::Nothing);
    }
    let under: Vec<&str> = names
        .into_iter()
        .filter(|name| *name != entry::FOLDER)
        .collect();
    if under.is_empty() || under.iter().any(|path| history::is_entry(path)) {
        Ok(Stands::Release)
    } else {
        Ok(Stands::NoEntry)
    }
}

/// Returns the surfaces that a waiting file which the change adds declares
/// removed, sorted and once: a file of the kind `removed` that breaks, read
/// as the changelog reads it. Each is a format whose loss is no break.
///
/// # Errors
///
/// Returns a failure of git when it cannot list the base.
fn retired(
    paths: &[Changed],
    from: &str,
    context: &Context,
    system: &dyn System,
) -> Result<Vec<String>, ToolFailure> {
    let prefix = format!("{}/", form::FOLDER);
    let waiting: Vec<&str> = paths
        .iter()
        .filter(|changed| !changed.deleted && changed.path.starts_with(&prefix))
        .map(|changed| changed.path.as_str())
        .collect();
    if waiting.is_empty() {
        return Ok(Vec::new());
    }
    let held = base::files(system, &context.root, from, &waiting, READING)?;
    let mut found = Vec::new();
    for path in waiting
        .into_iter()
        .filter(|path| !held.iter().any(|held| held == path))
    {
        let Ok(text) = system.read(&context.root.join(path)) else {
            continue;
        };
        let said = form::read(path, &text).said;
        if said.kind.as_deref() == Some("removed") && said.breaks == Some(true) {
            found.extend(said.surfaces);
        }
    }
    found.sort();
    found.dedup();
    Ok(found)
}

/// Returns the stage's own finding for each schema of `folder`, in the order
/// of their names, that states a format which an earlier one states too.
fn claimed_twice(folder: &str, context: &Context, system: &dyn System) -> Vec<Finding> {
    let shown = folder.trim_end_matches('/');
    let mut seen: Vec<(String, String)> = Vec::new();
    let mut found = Vec::new();
    for file in system.list(&context.root.join(shown)) {
        let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(stem) = name.strip_suffix(".json") else {
            continue;
        };
        // A schema that is not JSON is the generator's to refuse, and states
        // no format here.
        let Some(schema) = system
            .read(&file)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        else {
            continue;
        };
        let format = schema
            .get("$id")
            .and_then(Value::as_str)
            .unwrap_or(stem)
            .to_owned();
        let path = format!("{shown}/{name}");
        match seen.iter().find(|(claimed, _)| *claimed == format) {
            Some((_, first)) => found.push(Finding::new(
                OWN,
                &path,
                1,
                &format!("The file states the format `{format}`, which `{first}` states too, and a format has one schema"),
                "Give the file the `$id` of the format that it states, or remove one of the two",
            )),
            None => seen.push((format, path)),
        }
    }
    found
}

/// Judges one folder, `(folder, the commit measured from, the formats whose
/// removal the change declares)`, by `generator` among `generators`, against
/// the copy of it that the commit measured from holds.
fn judge(
    generator: &Generator,
    generators: &[Generator],
    (folder, from, retired): (&str, &str, &[String]),
    context: &Context,
    system: &dyn System,
) -> Outcome {
    let held =
        match base::files(system, &context.root, from, &[folder], READING).and_then(|files| {
            let files: Vec<&str> = files.iter().map(String::as_str).collect();
            base::texts(system, &context.root, from, &files, READING)
        }) {
            Ok(held) => held,
            Err(failed) => return Outcome::failed(failed),
        };
    if held.is_empty() {
        return Outcome::default();
    }
    let shown = folder.trim_end_matches('/');
    let copy = context.scratch("schemas").join("base").join(shown);
    let written = system.remove_folder(&copy).and_then(|()| {
        held.iter().try_for_each(|(path, text)| {
            system.write(&context.scratch("schemas").join("base").join(path), text)
        })
    });
    if let Err(why) = written {
        return Outcome::failed(ToolFailure::new(
            "xtask",
            &format!(
                "The base's copy of `{shown}` cannot be written to `{}`: {why}",
                copy.display()
            ),
            "Make the target directory writable, and run `cargo xtask verify` again.",
        ));
    }
    let copy = copy.to_string_lossy();
    let mut args = vec!["--against", copy.as_ref(), shown];
    for format in retired {
        args.extend(["--retired", format.as_str()]);
    }
    let invocation = generator.invocation(context, &args);
    let output = match generator.tool().launch(system, &invocation) {
        Ok(output) => output,
        Err(failed) => return failed,
    };
    let name = generator.name(generators);
    let mut judged = report::outcome(generator, &name, context, &invocation, &output).0;
    if unbuilt(&output.stdout) {
        judged.absorb(Outcome::failed(ToolFailure::new(
            &name,
            &format!(
                "The generator `{name}` could not be built, so nothing under `{shown}` was judged against the base"
            ),
            "Mend what the compiler's findings name, and run `cargo xtask verify` again.",
        )));
    }
    judged
}

/// Returns whether cargo's messages in `stdout` say that the build failed,
/// so that the generator never ran.
fn unbuilt(stdout: &str) -> bool {
    // The generator's own lines are no JSON, and are passed over here.
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .any(|message| {
            message.get("reason").and_then(serde_json::Value::as_str) == Some("build-finished")
                && message.get("success").and_then(serde_json::Value::as_bool) == Some(false)
        })
}
