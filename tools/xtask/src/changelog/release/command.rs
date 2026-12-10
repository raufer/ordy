// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask release --day YYYY-MM-DD [--minor] [--empty] [--alpha]`: the
//! command that prepares a release.
//!
//! It first reads, and refuses with findings, having written nothing, when
//! a waiting file, the table of surfaces, an entry or one of the tree's
//! numbers does not read, when a waiting file names no surface, when the
//! program's version is not the newest entry's, when the tree is not as its
//! commit holds it ([`steps::differing`]), or when the release has no
//! number ([`version`]):
//!
//! - the first release, with no entry yet, is the release that the
//!   program's manifest states;
//! - every later one is the next minor when a waiting file states `breaks =
//!   true`, and else the next patch, counted from the program's version, as
//!   [`Version::next`] counts them after an alpha;
//! - `--minor` makes any release the next minor, and nothing lowers one;
//! - `--alpha` makes it an alpha of the release that it would be, one above
//!   the newest alpha of that release among the entries, or its first;
//! - a release is numbered above every entry, and is of no earlier day than
//!   the newest of them;
//! - from 1.0 on the command numbers no release;
//! - with no waiting file there is no release, unless `--empty` asks for
//!   one that gathers none; with `--empty`, a file that waits is refused.
//!
//! Then it writes ([`steps::prepare`]), and prints the entry as one line of
//! JSON. The day is the one that `--day` gives. An alpha gathers the waiting
//! files as a release does; no beta and no release candidate is prepared
//! here.

use crate::changelog::form::{self, Left, Read};
use crate::changelog::release::day::is_day;
use crate::changelog::release::entry::{Change, Entry};
use crate::changelog::release::numbers::Numbers;
use crate::changelog::release::program::{self, OWN};
use crate::changelog::release::version::{Step, Version};
use crate::changelog::release::{FOLDER, PAGE, held, numbers, steps};
use crate::changelog::stage::{held_by, read_files};
use crate::changelog::surfaces;
use crate::ci::Printed;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::map::table::line_of;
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
    /// Whether the release is an alpha of the release that it would be.
    pub alpha: bool,
}

/// The instruction that every refused `release` command line gets.
const USAGE: &str = "Run `cargo xtask release --day YYYY-MM-DD [--minor] [--empty] [--alpha]`: `--day` gives the day of the release, `--minor` makes it the next minor whatever the waiting files ask, `--empty` makes a release that gathers no file, and `--alpha` makes it an alpha of the release that it would be. Each is given once.";

/// Reads the arguments that follow `cargo xtask release`.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `xtask` that names what it cannot read: an
/// argument that the command does not take, an option given twice, no day,
/// or a day that the calendar lacks.
pub fn parse(args: &[String]) -> Result<Ask, ToolFailure> {
    let refused = |message: &str| ToolFailure::new("xtask", message, USAGE);
    let mut day = None;
    let mut minor = false;
    let mut empty = false;
    let mut alpha = false;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let twice = match word.as_str() {
            "--day" => day.is_some(),
            "--minor" => minor,
            "--empty" => empty,
            "--alpha" => alpha,
            other => {
                return Err(refused(&format!("`release` takes no argument `{other}`.")));
            }
        };
        if twice {
            return Err(refused(&format!("`{word}` is given twice.")));
        }
        match word.as_str() {
            "--minor" => minor = true,
            "--empty" => empty = true,
            "--alpha" => alpha = true,
            _ => {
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
        }
    }
    let Some(day) = day else {
        return Err(refused("`release` is given no `--day`."));
    };
    Ok(Ask {
        day,
        minor,
        empty,
        alpha,
    })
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

/// Refuses a release of `ask` that gathers nothing unasked, or that is asked
/// to gather nothing while files wait.
fn gathers(ask: &Ask, changes: &[Change]) -> Result<(), Finding> {
    match (changes.first(), ask.empty) {
        (None, false) => Err(Finding::new(
            OWN,
            form::FOLDER,
            1,
            "No file waits under `changes/`, so a release would record no change.",
            "Add the file of each change that the release holds; for a release that changes no surface, run the command with `--empty`.",
        )),
        (Some(first), true) => Err(Finding::new(
            OWN,
            &format!("{}/{}.toml", form::FOLDER, first.name),
            1,
            &format!(
                "`--empty` asks for a release that gathers no file, and {} file(s) wait under `changes/`.",
                changes.len()
            ),
            "Run the command without `--empty`, so that the release gathers them.",
        )),
        (None, true) | (Some(_), false) => Ok(()),
    }
}

/// Returns the alpha of `release` that follows every alpha of it among
/// `entries`: its first where there is none.
fn alpha(release: Version, entries: &[Entry]) -> Version {
    let newest = entries
        .iter()
        .filter(|entry| entry.version.release() == release)
        .filter_map(|entry| entry.version.alpha)
        .max()
        .unwrap_or(0);
    Version {
        alpha: Some(newest.saturating_add(1)),
        ..release
    }
}

/// Returns the version of the release of `ask` that gathers `changes`, for
/// a program whose version is `program.0`, stated in the manifest
/// `program.1`, after `entries`.
///
/// # Errors
///
/// Returns one `[release]` finding when the release has no number: no file
/// waits and `--empty` is not given, a file waits and it is, the program is
/// at 1.0 or later, an entry holds the number or a later one, or the newest
/// entry is of a later day.
pub fn version(
    ask: &Ask,
    program: (Version, &str),
    entries: &[Entry],
    changes: &[Change],
) -> Result<Version, Finding> {
    let (stated, home) = program;
    gathers(ask, changes)?;
    let breaks = changes.iter().any(|change| change.breaks);
    let step = if breaks || ask.minor {
        Step::Minor
    } else {
        Step::Patch
    };
    let Some(following) = stated.next(step) else {
        return Err(Finding::new(
            OWN,
            home,
            1,
            &format!(
                "The program is at `{stated}`, and the command numbers no release from 1.0 on."
            ),
            "Keep the program below 1.0 until that numbering is built: `docs/versioning.md` lists it under \"Not built yet\".",
        ));
    };
    let release = if entries.is_empty() && !ask.minor {
        stated.release()
    } else {
        following
    };
    let version = if ask.alpha {
        alpha(release, entries)
    } else {
        release
    };
    let Some(newest) = entries.iter().max_by_key(|entry| entry.version) else {
        return Ok(version);
    };
    let last = newest.version;
    let kept = format!("{FOLDER}/{last}.toml");
    if version <= last {
        return Err(Finding::new(
            OWN,
            &kept,
            1,
            &format!(
                "The release would be `{version}`, and this entry holds `{last}`: a number is never used twice, and a release is numbered above the last."
            ),
            &format!(
                "State `{last}`, the last version released, as the program's version in `{home}`; the release then takes the number after it."
            ),
        ));
    }
    if ask.day < newest.day {
        return Err(Finding::new(
            OWN,
            &kept,
            1,
            &format!(
                "The release would be of `{}`, and this entry, the newest, is of `{}`: a release is of no earlier day than the one before it.",
                ask.day, newest.day
            ),
            &format!(
                "Give `--day` the day of the release: `{}` or a later one.",
                newest.day
            ),
        ));
    }
    Ok(version)
}

/// Holds what the command read of the tree before it writes.
struct Tree {
    /// Each waiting file, by its path, as it reads.
    files: Vec<(String, Read)>,
    /// The entries of the releases so far.
    entries: Vec<Entry>,
    /// The numbers that the tree states, and where.
    numbers: Numbers,
}

/// Reads what a release is made from: the waiting files, held to their form
/// and to the surfaces that the table or a release holds; the entries, held
/// to their form; the page, which is no link; and the tree's numbers, with
/// the program's version held to the newest entry's.
///
/// # Errors
///
/// Returns every finding of what does not read or does not agree, sorted.
fn read(context: &Context, system: &dyn System) -> Result<Tree, Outcome> {
    let root = &context.root;
    let mut findings = Vec::new();
    let files = read_files(context, system, &mut findings);
    let (entries, faults) = held::gathered(root, system);
    findings.extend(faults);
    findings.extend(held::patches(&entries));
    if system.is_link(&root.join(PAGE)) {
        findings.push(held::linked(PAGE));
    }
    let released: Vec<String> = held_by(&entries).collect();
    let table = format!("{}/{}", context.home, surfaces::FILE);
    let table = system
        .read(&root.join(&table))
        .map_err(|_| vec![surfaces::unread(&table)])
        .and_then(|text| surfaces::read(&table, &text));
    match table {
        Ok(table) => {
            for (path, read) in &files {
                findings.extend(form::held(path, read, &table, Left::Known(&released)));
            }
        }
        Err(faults) => findings.extend(faults),
    }
    if let Ok(stated) = program::stated(context, system) {
        let line = line_of(&stated.text, stated.at.0);
        findings.extend(held::program(
            &entries,
            stated.version,
            (stated.path.as_str(), line),
        ));
    }
    match numbers::read(context, system) {
        Ok(numbers) if findings.is_empty() => Ok(Tree {
            files,
            entries,
            numbers,
        }),
        Ok(_) => Err(found(findings)),
        Err(faults) => {
            findings.extend(faults);
            Err(found(findings))
        }
    }
}

/// Returns the outcome of `findings`, sorted, without repeats.
fn found(findings: Vec<Finding>) -> Outcome {
    let mut outcome = Outcome::found(findings);
    outcome.settle();
    outcome
}

/// Prepares the release that `ask` asks for, in the repository of
/// `context`, and returns the entry as the one line to print, with a note
/// of what was done.
///
/// # Errors
///
/// Returns an outcome of findings, with nothing written, when what the
/// command reads does not read or does not agree, when the tree differs
/// from its commit, or when the release has no number; and a failed tool
/// when git does not answer, when a file cannot be written or removed, or
/// when a lock file is not in line at the end: that failure names what the
/// run wrote and removed, and the commands that restore the tree.
pub fn run(ask: &Ask, context: &Context, system: &dyn System) -> Result<Printed, Outcome> {
    let Tree {
        files,
        entries,
        numbers,
    } = read(context, system)?;
    if let Some(finding) = steps::differing(context, system, &numbers).map_err(Outcome::failed)? {
        return Err(found(vec![finding]));
    }
    let changes = changes(&files);
    let version = version(
        ask,
        (numbers.product, numbers.home.as_str()),
        &entries,
        &changes,
    )
    .map_err(|finding| found(vec![finding]))?;
    let entry = Entry {
        version,
        day: ask.day.clone(),
        changes,
    };
    let waiting: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    steps::prepare(context, system, &numbers, &entries, &entry, &waiting)
}

#[cfg(test)]
mod tests;
