// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask release --day YYYY-MM-DD [--minor] [--empty]`: the command
//! that prepares a release.
//!
//! It reads every file that waits under `changes/`, the entries under
//! `releases/` and the program's version, and refuses with findings, having
//! written nothing, when one of them does not read, when a waiting file
//! names no row of the table of surfaces, or when the release has no
//! number:
//!
//! - the first release, with no entry yet, carries the version that the
//!   program's manifest states;
//! - every later one is the next minor when a waiting file states `breaks =
//!   true`, and else the next patch, counted from the program's version;
//! - `--minor` makes any release the next minor, and nothing lowers one;
//! - a release is numbered above every entry: a number is never used twice;
//! - with no waiting file there is no release, unless `--empty` asks for
//!   one that gathers none; with `--empty`, a file that waits is refused.
//!
//! Then it writes, in this order: the version's entry; the removal of each
//! file that it gathered; `CHANGELOG.md`, from every entry; and the
//! program's version, where it is stated, when the release raises it. It
//! prints the entry as one line of JSON. A file that cannot be written or
//! removed is the command's own failure, and what was written before it
//! stays: git restores the tree.
//!
//! The day is the one that `--day` gives. A pre-release is not prepared
//! here: it gathers nothing, and the files wait for the release itself.

use crate::changelog::form::{self, Left, Read};
use crate::changelog::release::day::is_day;
use crate::changelog::release::entry::{self, Change, Entry};
use crate::changelog::release::held;
use crate::changelog::release::page::page;
use crate::changelog::release::program::{self, LINT, Stated};
use crate::changelog::release::version::{Step, Version};
use crate::changelog::release::{FOLDER, PAGE};
use crate::changelog::stage::read_files;
use crate::changelog::surfaces;
use crate::ci::Printed;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::system::System;

/// Holds what the command line of `release` asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The day of the release, `YYYY-MM-DD`.
    pub day: String,
    /// Whether the release is the next minor, whatever the files ask.
    pub minor: bool,
    /// Whether the release gathers no file.
    pub empty: bool,
}

/// The instruction that every refused `release` command line gets.
const USAGE: &str = "Run `cargo xtask release --day YYYY-MM-DD [--minor] [--empty]`: `--day` gives the day of the release, `--minor` makes it the next minor whatever the waiting files ask, and `--empty` makes a release that gathers no file.";

/// Reads the arguments that follow `cargo xtask release`.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `xtask` that names what it cannot read.
pub fn parse(args: &[String]) -> Result<Ask, ToolFailure> {
    let refused = |message: &str| ToolFailure::new("xtask", message, USAGE);
    let mut day = None;
    let mut minor = false;
    let mut empty = false;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--day" => {
                day = match words.next() {
                    Some(given) if is_day(given) => Some(given.clone()),
                    Some(given) => {
                        return Err(refused(&format!(
                            "`--day {given}` names no day of the form `YYYY-MM-DD`."
                        )));
                    }
                    None => return Err(refused("`--day` is given no day.")),
                };
            }
            "--minor" => minor = true,
            "--empty" => empty = true,
            other => {
                return Err(refused(&format!("`release` takes no argument `{other}`.")));
            }
        }
    }
    let Some(day) = day else {
        return Err(refused("`release` is given no `--day`."));
    };
    Ok(Ask { day, minor, empty })
}

/// Returns each waiting file as the change that an entry holds, in the
/// order of the names. Every file here has its form, so each key reads.
fn changes(files: &[(String, Read)]) -> Vec<Change> {
    let mut changes: Vec<Change> = files
        .iter()
        .map(|(path, read)| Change {
            name: form::file_name(path)
                .and_then(|name| name.strip_suffix(".toml"))
                .unwrap_or_default()
                .to_owned(),
            kind: read.said.kind.clone().unwrap_or_default(),
            breaks: read.said.breaks.unwrap_or_default(),
            surfaces: read.said.surfaces.clone(),
            text: read.said.text.clone().unwrap_or_default(),
        })
        .collect();
    changes.sort_by(|before, after| before.name.cmp(&after.name));
    changes
}

/// Returns the version of the release that gathers `changes`, for a program
/// whose version is `stated`, after `entries`.
///
/// # Errors
///
/// Returns one `[release]` finding when the release has no number: no file
/// waits and `--empty` is not given, a file waits and it is, the program is
/// at 1.0 or later, or an entry holds the number or a later one.
pub fn version(
    ask: &Ask,
    stated: &Stated,
    entries: &[Entry],
    changes: &[Change],
) -> Result<Version, Finding> {
    match (changes.first(), ask.empty) {
        (None, false) => {
            return Err(Finding::new(
                LINT,
                form::FOLDER,
                1,
                "No file waits under `changes/`, so a release would record no change.",
                "Add the file of each change that the release holds; for a release that changes no surface, run the command with `--empty`.",
            ));
        }
        (Some(first), true) => {
            return Err(Finding::new(
                LINT,
                &format!("{}/{}.toml", form::FOLDER, first.name),
                1,
                &format!(
                    "`--empty` asks for a release that gathers no file, and {} file(s) wait under `changes/`.",
                    changes.len()
                ),
                "Run the command without `--empty`, so that the release gathers them.",
            ));
        }
        (None, true) | (Some(_), false) => {}
    }
    let breaks = changes.iter().any(|change| change.breaks);
    let version = if entries.is_empty() && !ask.minor {
        stated.version
    } else {
        let step = if breaks || ask.minor {
            Step::Minor
        } else {
            Step::Patch
        };
        stated.version.next(step).ok_or_else(|| {
            Finding::new(
                LINT,
                &stated.path,
                1,
                &format!(
                    "The program is at `{}`, and the command numbers no release from 1.0 on.",
                    stated.version
                ),
                "Number the release by hand, as `docs/versioning.md` states for 1.0 and later: its entry under `releases/`, `CHANGELOG.md` and the program's version.",
            )
        })?
    };
    match entries.iter().map(|entry| entry.version).max() {
        Some(last) if version <= last => Err(Finding::new(
            LINT,
            &format!("{FOLDER}/{last}.toml"),
            1,
            &format!(
                "The release would be `{version}`, and this entry holds `{last}`: a number is never used twice, and a release is numbered above the last."
            ),
            &format!(
                "Set the program's version in `{}` to `{last}`, the last version released; the release then takes the number after it.",
                stated.path
            ),
        )),
        Some(_) | None => Ok(version),
    }
}

/// Returns the failure of the command for the file at `path`, which could
/// not be `done`, for the system's reason.
fn failed(path: &str, done: &str, why: &str) -> Outcome {
    Outcome::failed(ToolFailure::new(
        LINT,
        &format!("`{path}` could not be {done}: {why}."),
        "Make the repository's folders writable, restore the tree with git, and run the command again.",
    ))
}

/// Prepares the release that `ask` asks for, in the repository of
/// `context`: writes its entry, removes the files that it gathered, writes
/// `CHANGELOG.md` and raises the program's version, and returns the entry
/// as the one line to print, with a note of what was done.
///
/// # Errors
///
/// Returns an outcome of findings, with nothing written, when a waiting
/// file, the table of surfaces, an entry or the program's version does not
/// read, or when the release has no number; and a failed tool when a file
/// cannot be written or removed.
pub fn run(ask: &Ask, context: &Context, system: &dyn System) -> Result<Printed, Outcome> {
    let root = &context.root;
    let mut findings = Vec::new();
    let files = read_files(context, system, &mut findings);
    let table = format!("{}/{}", context.home, surfaces::FILE);
    let read = system
        .read(&root.join(&table))
        .map_err(|_| vec![surfaces::unread(&table)])
        .and_then(|text| surfaces::read(&table, &text));
    match read {
        Ok(table) => {
            for (path, read) in &files {
                findings.extend(form::held(path, read, &table, Left::Unknown));
            }
        }
        Err(faults) => findings.extend(faults),
    }
    let (mut entries, faults) = held::gathered(root, system);
    findings.extend(faults);
    let stated = match program::stated(context, system) {
        Ok(stated) if findings.is_empty() => stated,
        Ok(_) => return Err(Outcome::found(findings)),
        Err(finding) => {
            findings.push(finding);
            return Err(Outcome::found(findings));
        }
    };
    let changes = changes(&files);
    let version = version(ask, &stated, &entries, &changes)
        .map_err(|finding| Outcome::found(vec![finding]))?;
    let entry = Entry {
        version,
        day: ask.day.clone(),
        changes,
    };
    let write = |path: &str, text: &str| {
        system
            .write(&root.join(path), text)
            .map_err(|why| failed(path, "written", &why))
    };
    let kept = format!("{FOLDER}/{version}.toml");
    write(&kept, &entry::written(&entry))?;
    for (path, _) in &files {
        system
            .remove(&root.join(path))
            .map_err(|why| failed(path, "removed", &why))?;
    }
    entries.push(entry.clone());
    write(PAGE, &page(&entries))?;
    let program = if stated.version == version {
        format!(
            "left the program at `{version}`, as `{}` states it",
            stated.path
        )
    } else {
        write(&stated.path, &program::raised(&stated, version))?;
        format!(
            "raised the program from `{}` to `{version}` in `{}`",
            stated.version, stated.path
        )
    };
    Ok(Printed {
        lines: vec![entry::json(&entry)],
        notes: vec![format!(
            "`release` gathered {} file(s) of `changes/` into `{kept}` for {}, wrote `{PAGE}` and {program}.",
            files.len(),
            ask.day
        )],
        commands: Vec::new(),
    })
}

#[cfg(test)]
mod tests;
