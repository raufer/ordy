// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the secret scanner's findings stand in the commits that a run
//! judges: `cargo xtask scanned`.
//!
//! The job `scan` of the workflow gives the scanner the commits as one
//! stream on its standard input: what `git log -p --text -m` prints of the
//! range, so that a merge's diff, a file that git calls binary and a
//! commit's message are all text in it. The scanner is started in an empty
//! folder, with the one configuration that the job writes, so nothing of
//! the tree is its configuration: it knows no path to pass over, and reads
//! no list of findings to pass over. What it reports is a rule and a line of
//! that stream, and nothing a person can look up.
//!
//! `cargo xtask scanned --from REF --to REF --report FILE [--summary FILE]`
//! asks git for the same stream again and places each line that the report
//! names:
//!
//! | The line | What it is |
//! |---|---|
//! | a line that a commit adds | a finding, at the file and the file's line, with the commit |
//! | a line of what git shows of a commit before its files: its header or its message | a finding, at the commit, by its line in what git prints of it |
//! | a line of a file's diff that is no line of the file: its name, or the line that git shows above a change | a finding, at the commit in the same way: the file is not named, since its name may be what was matched, and nor is it named for any other line of it |
//! | a line that a commit removes, or leaves as it was beside a change | a note, and red on no run: the line is the base's and the change does not add it, and the change that takes a secret out must be able to pass. With `--summary`, the note is a line of the run's summary and an annotation too, so that it is seen |
//!
//! No finding and no note shows the text that was matched. The report is
//! read whole or not at all: a report that is no list of findings, a report
//! of none, a line that the stream does not hold and a line that cannot be
//! placed are failures of the tool, never a pass.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::changed;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::system::System;

/// The job of the workflow that asks, which titles what the run is told.
pub const JOB: &str = "scan";

/// The scanner, whose rules name the findings: `gitleaks::<rule>`.
pub const SCANNER: &str = "gitleaks";

/// What git is asked for the stream, before the range: the words of the
/// workflow's own line, which the tool's tests hold equal to these.
pub const STREAM: [&str; 5] = ["log", "-p", "--text", "-m", "--end-of-options"];

/// What to do about a secret that a change adds.
const FIX: &str = "Take the secret out of service first: it is public from the push on. Then make the change again on a branch whose commits never held it, since a later commit that removes the line leaves the commit that adds it in the change. No file and no comment of the tree makes the scanner pass over it.";

/// Holds what the command is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The commit that the scan starts after.
    pub from: String,
    /// The last commit that it reads.
    pub to: String,
    /// The scanner's report, a file in JSON.
    pub report: PathBuf,
    /// The run's summary, where the service gives one.
    pub summary: Option<PathBuf>,
}

/// Holds one line that the scanner's report names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Found {
    /// The line of the stream, from 1.
    pub line: usize,
    /// The scanner's rule.
    pub rule: String,
}

/// Names what a line of the stream is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// A line that the commit adds to the file, by the file's line.
    Added(String, u32),
    /// A line that the commit removes from the file, by its line before.
    Removed(String, u32),
    /// A line of the file that the commit leaves as it was, by its line.
    Kept(String, u32),
    /// A line of the file's diff that is no line of the file: its name, or
    /// the line that git shows above a change.
    Named(String),
    /// A line of what git shows of the commit before its files: its header
    /// or its message.
    Shown,
}

/// Holds where a line of the stream stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The commit, by its whole hash.
    pub commit: String,
    /// The line of what git prints of the commit, from 1 at its header.
    pub shown: u32,
    /// What the line is.
    pub part: Part,
}

/// Reads the scanner's report: a list, each entry with its rule and the line
/// of the stream that it matched.
///
/// # Errors
///
/// Returns why, as a sentence, when the text is not such a report.
pub fn found(report: &str) -> Result<Vec<Found>, String> {
    let value: Value =
        serde_json::from_str(report).map_err(|error| format!("It is not JSON: {error}"))?;
    let listed = value.as_array().ok_or("It is no list of findings.")?;
    let mut found = Vec::new();
    for entry in listed {
        let rule = entry
            .get("RuleID")
            .and_then(Value::as_str)
            .filter(|rule| !rule.is_empty())
            .ok_or("A finding states no `RuleID`.")?;
        let line = entry
            .get("StartLine")
            .and_then(Value::as_u64)
            .and_then(|line| usize::try_from(line).ok())
            .filter(|line| *line > 0)
            .ok_or("A finding states no `StartLine` from 1.")?;
        found.push(Found {
            line,
            rule: rule.to_owned(),
        });
    }
    found.sort();
    found.dedup();
    Ok(found)
}

/// Holds one change of a file's diff as it is read: the next line of the
/// file before and after, and how many of each the change still holds.
struct Hunk {
    old: u32,
    new: u32,
    old_left: u32,
    new_left: u32,
}

/// Reads the two ranges of a line `@@ -a,b +c,d @@`; a count that is not
/// stated is 1.
fn hunk(line: &str) -> Option<Hunk> {
    let mut words = line.strip_prefix("@@ -")?.split(' ');
    let range = |word: &str| -> Option<(u32, u32)> {
        match word.split_once(',') {
            Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
            None => Some((word.parse().ok()?, 1)),
        }
    };
    let (old, old_left) = range(words.next()?)?;
    let (new, new_left) = range(words.next()?.strip_prefix('+')?)?;
    Some(Hunk {
        old,
        new,
        old_left,
        new_left,
    })
}

/// The file that a header of a diff names: the path after the prefix that
/// git gives the side, without the quotes and the tab that git may add.
fn named(header: &str, prefix: &str) -> Option<String> {
    let path = header.trim_end_matches('\t').trim_matches('"');
    path.strip_prefix(prefix).map(str::to_owned)
}

/// Reads a line of a commit that is no line of a change: the opening of a
/// file's diff, the name of one of its sides, or the opening of a change.
fn header(line: &str, file: &mut Option<String>, change: &mut Option<Hunk>) {
    if let Some(names) = line.strip_prefix("diff --git ") {
        let name = names.rsplit_once(" b/").map_or(names, |(_, path)| path);
        *file = Some(name.to_owned());
        *change = None;
    } else if file.is_some() {
        *change = hunk(line);
        let side = line
            .strip_prefix("+++ ")
            .and_then(|path| named(path, "b/"))
            .or_else(|| line.strip_prefix("--- ").and_then(|path| named(path, "a/")));
        if let Some(side) = side {
            *file = Some(side);
        }
    }
}

/// Reads a line of a change of `file`, and moves the change on by it. Git's
/// own remark on a line with no line break at its end, and anything that is
/// no line of a change, is no line of the file.
fn changed_line(line: &str, file: &str, change: &mut Hunk) -> Part {
    let file = file.to_owned();
    match line.chars().next() {
        Some('+') if change.new_left > 0 => {
            change.new += 1;
            change.new_left -= 1;
            Part::Added(file, change.new - 1)
        }
        Some('-') if change.old_left > 0 => {
            change.old += 1;
            change.old_left -= 1;
            Part::Removed(file, change.old - 1)
        }
        Some(' ') | None if change.old_left > 0 && change.new_left > 0 => {
            change.old += 1;
            change.new += 1;
            change.old_left -= 1;
            change.new_left -= 1;
            Part::Kept(file, change.new - 1)
        }
        Some(_) | None => Part::Named(file),
    }
}

/// Returns where each line of `wanted` stands in `stream`, what `git log
/// -p` printed, by the line, from 1. A line that stands before any commit
/// has no place, and a line that the stream does not hold is not returned.
#[must_use]
pub fn places(stream: &str, wanted: &BTreeSet<usize>) -> Vec<(usize, Option<Place>)> {
    let mut placed = Vec::new();
    let (mut commit, mut opened) = (None::<&str>, 0);
    let mut file = None::<String>;
    let mut change = None::<Hunk>;
    for (index, line) in stream.split('\n').enumerate() {
        let at = index + 1;
        let within = change
            .as_mut()
            .filter(|change| change.old_left + change.new_left > 0);
        let part = if let (Some(change), Some(file)) = (within, &file) {
            Some(changed_line(line, file, change))
        } else if let Some(rest) = line.strip_prefix("commit ") {
            commit = rest.split(' ').next();
            opened = at;
            file = None;
            change = None;
            Some(Part::Shown)
        } else if commit.is_some() {
            header(line, &mut file, &mut change);
            Some(file.clone().map_or(Part::Shown, Part::Named))
        } else {
            None
        };
        if wanted.contains(&at) {
            let place = commit.zip(part).map(|(commit, part)| Place {
                commit: commit.to_owned(),
                shown: u32::try_from(at - opened + 1).unwrap_or(u32::MAX),
                part,
            });
            placed.push((at, place));
        }
    }
    placed
}

/// A commit as a person names it: the first twelve characters of its hash.
fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

/// Where a line stands for a reader when its file cannot be named: the
/// line of what git prints of the commit.
fn shown(place: &Place) -> String {
    format!(
        "line {} of what `git show --text -m {}` prints",
        place.shown,
        short(&place.commit)
    )
}

/// The finding of a rule that matched at `place`, or `None` for a line that
/// the change does not add. A file of `unnamed`, whose name the scanner
/// matched, is never named: its name may be the secret.
fn finding(rule: &str, place: &Place, unnamed: &BTreeSet<&str>) -> Option<Finding> {
    let id = format!("{SCANNER}::{rule}");
    let commit = short(&place.commit);
    let by_commit = |what: &str| {
        Finding::new(
            &id,
            commit,
            place.shown,
            &format!(
                "The secret scanner's rule `{rule}` matches {}: {what}",
                shown(place)
            ),
            FIX,
        )
    };
    match &place.part {
        Part::Added(file, line) if !unnamed.contains(file.as_str()) => Some(Finding::new(
            &id,
            file,
            *line,
            &format!(
                "The secret scanner's rule `{rule}` matches this line, which the commit `{commit}` adds"
            ),
            FIX,
        )),
        Part::Added(..) => Some(by_commit(
            "a line that the commit adds to a file whose name the scanner matches too, so the file is not named here",
        )),
        Part::Named(_) => Some(by_commit(
            "a line of a file's diff that is no line of the file, such as the file's name, which is not repeated here",
        )),
        Part::Shown => Some(by_commit("the commit's header or its message")),
        Part::Removed(..) | Part::Kept(..) => None,
    }
}

/// The note for a rule that matched a line that the change does not add.
fn note(rule: &str, place: &Place, unnamed: &BTreeSet<&str>) -> Option<String> {
    let (does, file, line) = match &place.part {
        Part::Removed(file, line) => ("removes", file, line),
        Part::Kept(file, line) => ("leaves as it was", file, line),
        Part::Added(..) | Part::Named(_) | Part::Shown => return None,
    };
    let stands = if unnamed.contains(file.as_str()) {
        shown(place)
    } else {
        format!("`{file}:{line}`")
    };
    Some(format!(
        "the secret scanner's rule `{rule}` matches {stands}, a line that the commit `{}` {does}. The change does not add it, so it is no finding of this run; if it is a secret, it is in the history already, and is taken out of service whatever this change does.",
        short(&place.commit)
    ))
}

/// The failure of `xtask` for a report or a stream that cannot be judged.
fn unjudged(what: &str) -> Outcome {
    Outcome::failed(ToolFailure::new(
        "xtask",
        what,
        "Give `--report` what the scanner wrote of the stream of `--from` to `--to`, unchanged; a scan that cannot be placed is never read as clean.",
    ))
}

/// Places what the scanner reported, and returns the notes of a run in which
/// the change adds none of it. Where a summary is given, each finding and
/// each note is written to it too.
///
/// # Errors
///
/// Returns the outcome to print instead: a finding for each line that the
/// change adds, or the failure that stopped the placing.
pub fn judge(system: &dyn System, asked: &Asked) -> Result<Vec<String>, Outcome> {
    let report = system.read(&asked.report).map_err(|why| {
        unjudged(&format!(
            "The scanner's report, `{}`, cannot be read: {why}",
            asked.report.display()
        ))
    })?;
    let reported = found(&report).map_err(|why| {
        unjudged(&format!(
            "The scanner's report, `{}`, cannot be read. {why}",
            asked.report.display()
        ))
    })?;
    if reported.is_empty() {
        return Err(unjudged(&format!(
            "The scanner's report, `{}`, holds no finding, and `scanned` is asked where the scanner found one",
            asked.report.display()
        )));
    }
    let range = format!("{}..{}", asked.from, asked.to);
    let mut args = STREAM.to_vec();
    args.push(&range);
    let stream = changed::git(system, Path::new("."), &args, "the stream of the commits")
        .map_err(Outcome::failed)?
        .stdout;
    let wanted: BTreeSet<usize> = reported.iter().map(|found| found.line).collect();
    let placed = places(&stream, &wanted);
    let unnamed: BTreeSet<&str> = placed
        .iter()
        .filter_map(|(_, place)| match place.as_ref().map(|place| &place.part) {
            Some(Part::Named(file)) => Some(file.as_str()),
            Some(Part::Added(..) | Part::Removed(..) | Part::Kept(..) | Part::Shown) | None => None,
        })
        .collect();
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    for found in &reported {
        let place = placed
            .iter()
            .find(|(line, _)| *line == found.line)
            .and_then(|(_, place)| place.as_ref())
            .ok_or_else(|| {
                unjudged(&format!(
                    "The scanner's report names line {} of the stream, and what git prints of `{range}` holds no such line of a commit",
                    found.line
                ))
            })?;
        findings.extend(finding(&found.rule, place, &unnamed));
        notes.extend(note(&found.rule, place, &unnamed));
    }
    findings.sort();
    findings.dedup();
    notes.sort();
    notes.dedup();
    if let Some(summary) = &asked.summary {
        let already = system.read(summary).unwrap_or_default();
        let mut lines = vec![said(findings.len(), notes.len())];
        lines.extend(findings.iter().map(|finding| format!("- {finding}")));
        lines.extend(notes.iter().map(|note| format!("- note: {note}")));
        system
            .write(summary, &format!("{already}{}\n", lines.join("\n")))
            .map_err(|why| {
                Outcome::failed(ToolFailure::new(
                    "xtask",
                    &format!(
                        "The run's summary, `{}`, cannot be written: {why}",
                        summary.display()
                    ),
                    "Give `--summary` the file that the service names for the step's summary, or leave it out.",
                ))
            })?;
    }
    if findings.is_empty() {
        Ok(notes)
    } else {
        Err(Outcome::found(findings))
    }
}

/// What the run says of what the scanner matched, as one sentence.
fn said(findings: usize, notes: usize) -> String {
    if findings > 0 {
        format!(
            "The secret scanner matched {findings} place(s) that the change adds, each a finding of this run by its commit, its file and its line; the matched text is shown nowhere."
        )
    } else {
        format!(
            "The secret scanner matched {notes} line(s), each one that the change removes or leaves as it was: nothing that the change adds was matched."
        )
    }
}

#[cfg(test)]
mod tests;
