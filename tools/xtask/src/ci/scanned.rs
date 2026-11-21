// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the secret scanner's findings stand in the commits that a run
//! judges: `cargo xtask scanned`.
//!
//! The job `scan` of the workflow gives the scanner the commits as one
//! stream on its standard input: what `git log -p --text -m
//! --unified=2147483647` prints of the range, so that a merge's diff, a
//! file that git calls binary and a commit's message are all text in it,
//! and each file that a commit changes stands whole: a match of several
//! lines may open far above the line that the commit adds, and a stream
//! that shows three lines around a change never shows the scanner such a
//! match. The scanner is started in an empty folder, with the one
//! configuration that the job writes, so nothing of the tree is its
//! configuration: it knows no path to pass over, and reads no list of
//! findings to pass over. What it reports is a rule and the lines that it
//! matched, and nothing a person can look up.
//!
//! The scanner at its pin judges what it reads in pieces. For each it asks
//! for 100,000 bytes, and gets them where its buffer of 4,096 bytes is
//! empty, and else only what that buffer still holds; then it runs on
//! through the buffer, for at most 25,000 bytes, to the next run of white
//! space that holds two line ends. What git prints of an added file holds
//! no such run, so a piece ends inside a line, and a match of one line
//! that lies across that end is not found. So the job hands the scanner
//! the stream twice, each time as a file, and a match of either scan is a
//! match ([`report`]). Once with an empty line after each of its lines: a
//! piece then ends at the end of the line that it stopped in, and inside no
//! line of 25,000 bytes or fewer. But the buffer is then seldom empty where
//! a piece ends, so most pieces after the first are some 4,000 bytes, too
//! short for many a match of several lines, until one ends where the buffer
//! does and a piece of 100,000 bytes starts again. And once plain, where a
//! piece ends at an empty line of a file or after 25,000 bytes: a match of
//! several lines is whole there far more often. The job's canary proves on
//! every run that it lies across the end of a piece: the plain scan must
//! find its token fewer times than the other scan does. The
//! configuration is the scanner's own rules and one rule more,
//! `private-key-opening-line`: the line that opens a private key in the PEM
//! form is a match by itself, since the scanner's own rule for a key needs
//! the opening line, the body and the closing line in one piece.
//!
//! What stays a limit, each by the scanner's pieces. A match of one line
//! inside a line longer than 25,000 bytes that lies across the end of a
//! piece is not found, so the run is told of each such line ([`long`]). A
//! match of several lines, under a rule other than the opening line's, that
//! lies across the end of a piece in both scans is not found. A key's body
//! added below an opening line that the base already holds, where the two
//! fall in different pieces in both scans, is not found.
//!
//! `cargo xtask scanned --stream FILE [--report FILE] [--plain FILE]
//! [--summary FILE]` reads the job's copy of the stream, in which every
//! byte that is no printable ASCII, tab or line break is a `?`, so that its
//! lines are the stream's and hold as many bytes. The job gives it the
//! report of each scan that found a match, `--report` for the scan with the
//! empty lines and `--plain` for the plain one, and neither where both
//! ended clean and the stream holds a line longer than 25,000 bytes. It
//! places each match by every line of its span, from the stream's line of
//! its `StartLine` to that of its `EndLine` ([`stream`]):
//!
//! | A line of the span | Does the commit add it? |
//! |---|---|
//! | a line that the commit adds to a file | yes; for a commit with more than one parent, only when its difference against every parent adds it |
//! | a line of the commit's header or message | yes |
//! | a line of a file's diff that is no line of the file, such as its name | yes, with the same rule for a commit with more than one parent |
//! | a line inside a change that carries no mark of one | yes: what cannot be read is never taken for a line of the base |
//! | a line that the commit removes, or leaves as it was, wherever it stands in the file | no |
//! | the line that git prints after the marks of a change's header, where a stream shows less than the file | no: it is a line of the file as it was before the change |
//!
//! A match is a finding when the commit adds any line of its span, at the
//! first such line. It is a note, and red on no run, only when the commit
//! adds no line of it: what it matched is the base's, or a parent's, which
//! is a commit of the range and is judged as its own, or is the base's,
//! which was judged when it landed; and the change that takes a secret out
//! must be able to pass. With `--summary`, each note is a line of the run's
//! summary and a warning beside the run, so that it is seen; and so is what
//! the run is told of each file that holds a line longer than 25,000 bytes.
//!
//! No finding and no note shows the text that was matched, and a file whose
//! name was matched is never named. A file's name is printed as git gives
//! it: one that git prints in quotes, with its own escapes, stays so. The
//! report is read whole or not at all: a report that is no list of matches,
//! a report of none, and a line that the stream does not hold or that stands
//! before any commit are failures of the tool, never a pass.
//!
//! The job asks the tool of the base, never the change's own, so that only
//! the base's code may say that a match is no finding.

pub mod long;
pub mod report;
pub mod stream;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::finding::{Finding, Outcome, ToolFailure};
use crate::system::System;

use self::report::Found;
use self::stream::{Part, Place, Read};

/// The job of the workflow that asks, which titles what the run is told.
pub const JOB: &str = "scan";

/// The scanner, whose rules name the findings: `gitleaks::<rule>`.
pub const SCANNER: &str = "gitleaks";

/// What the job asks git for the stream, before what to read: the words of
/// the workflow's own two lines, which the tool's tests hold equal to these.
/// The context is the widest that git reads as a number, so that git prints
/// each file that a commit changes whole.
pub const STREAM: [&str; 6] = [
    "log",
    "-p",
    "--text",
    "-m",
    "--unified=2147483647",
    "--end-of-options",
];

/// What to do about a secret that a change adds.
const FIX: &str = "Take the secret out of service first: it is public from the push on. Then make the change again on a branch whose commits never held it, since a later commit that removes the line leaves the commit that adds it in the change. No file and no comment of the tree makes the scanner pass over it.";

/// Why a match on a line of the base is no finding.
const BASE: &str = "The change does not add it, so it is no finding of this run; if it is a secret, it is in the history already, and is taken out of service whatever this change does.";

/// Why a match on a line that a merge takes from a parent is no finding.
const PARENT: &str = "The merge does not add it, so it is no finding of the merge: the commit that adds it is judged where it stands, in this change or before it.";

/// Holds what the command is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The job's copy of the stream that the scanner read.
    pub stream: PathBuf,
    /// The scanner's report of the stream with an empty line after each of
    /// its lines, a file in JSON, where that scan found a match.
    pub report: Option<PathBuf>,
    /// Its report of the stream handed plain, where that scan found one.
    pub plain: Option<PathBuf>,
    /// The run's summary, where the service gives one.
    pub summary: Option<PathBuf>,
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

/// The finding of a match whose first line that the commit adds stands at
/// `place`. A file of `unnamed`, whose name the scanner matched, is never
/// named: its name may be the secret.
fn finding(found: &Found, place: &Place, unnamed: &BTreeSet<&str>) -> Finding {
    let (rule, commit) = (&found.rule, short(&place.commit));
    let id = format!("{SCANNER}::{rule}");
    let by_commit = |what: &str| {
        let said = format!(
            "The secret scanner's rule `{rule}` matches {}: {what}",
            shown(place)
        );
        Finding::new(&id, commit, place.shown, &said, FIX)
    };
    match &place.part {
        Part::Added(file, line) if !unnamed.contains(file.as_str()) => {
            let said = if found.start == found.end {
                format!(
                    "The secret scanner's rule `{rule}` matches this line, which the commit `{commit}` adds"
                )
            } else {
                format!(
                    "The secret scanner's rule `{rule}` matches {} lines of what git prints of the commit `{commit}`, and this is the first of them that the commit adds",
                    found.end - found.start + 1
                )
            };
            // The name is git's own text, quotes and escapes among it: it
            // is printed as git gives it, and none of it is read as a path.
            let mut made = Finding::new(&id, file, *line, &said, FIX);
            made.path.clone_from(file);
            made
        }
        Part::Added(..) => by_commit(
            "a line that the commit adds to a file whose name the scanner matches too, so the file is not named here",
        ),
        Part::Named(_) => by_commit(
            "a line of a file's diff that is no line of the file, such as the file's name, which is not repeated here",
        ),
        Part::Unread(_) => by_commit(
            "a line inside a change that carries no mark of a line added, removed or left, so it is taken for one that the commit adds",
        ),
        Part::Shown => by_commit("the commit's header or its message"),
        Part::Removed(..) | Part::Kept(..) | Part::Above(_) => {
            by_commit("a line that is not taken for one that the commit leaves out or as it was")
        }
    }
}

/// The note of a match of which the commit adds no line, by its first line;
/// `why` says why it is no finding.
fn note(found: &Found, place: &Place, why: &str, unnamed: &BTreeSet<&str>) -> String {
    let commit = short(&place.commit);
    let at = |file: &String, line: &u32| {
        if unnamed.contains(file.as_str()) {
            shown(place)
        } else {
            format!("`{file}:{line}`")
        }
    };
    let stands = match &place.part {
        Part::Removed(file, line) => format!(
            "{}, a line that the commit `{commit}` removes",
            at(file, line)
        ),
        Part::Kept(file, line) => {
            format!(
                "{}, a line that the commit `{commit}` leaves as it was",
                at(file, line)
            )
        }
        Part::Above(file) if !unnamed.contains(file.as_str()) => format!(
            "the line of `{file}` that git prints above a change of the commit `{commit}`, a line that the commit leaves as it was"
        ),
        Part::Added(file, line) => format!(
            "{}, a line that the commit `{commit}` takes from a parent of its own, which holds it already",
            at(file, line)
        ),
        Part::Above(_) | Part::Named(_) | Part::Unread(_) | Part::Shown => format!(
            "{}, a line that the commit `{commit}` does not add",
            shown(place)
        ),
    };
    let lines = found.end - found.start + 1;
    let spans = if lines == 1 {
        String::new()
    } else {
        format!("{lines} lines, none of which the commit adds, from ")
    };
    format!(
        "the secret scanner's rule `{}` matches {spans}{stands}. {}",
        found.rule, why
    )
}

/// The failure of `xtask` for a report or a stream that cannot be judged.
fn unjudged(what: &str) -> Outcome {
    Outcome::failed(ToolFailure::new(
        "xtask",
        what,
        "Give `--stream` the job's copy of the stream, and `--report` and `--plain` what the scanner wrote of it with the empty lines and plain, unchanged; a scan that cannot be placed is never read as clean.",
    ))
}

/// Holds what was read for a judgment: the matches of the report, the
/// lines of the stream that are longer than the scanner can be relied on
/// in, and where each line of either stands.
struct Placed {
    reported: Vec<Found>,
    long: BTreeSet<usize>,
    read: Read,
}

/// Reads the stream's copy, and the report where one is given.
fn placed(system: &dyn System, asked: &Asked) -> Result<Placed, Outcome> {
    let text = |path: &PathBuf, whose: &str| {
        system.read(path).map_err(|why| {
            unjudged(&format!(
                "{whose}, `{}`, cannot be read: {why}",
                path.display()
            ))
        })
    };
    let mut reported = Vec::new();
    let reports: [(&Option<PathBuf>, report::Reader); 2] = [
        (&asked.report, report::handed),
        (&asked.plain, report::plain),
    ];
    for (path, read) in reports {
        let Some(path) = path else { continue };
        let found = read(&text(path, "The scanner's report")?).map_err(|why| {
            unjudged(&format!(
                "The scanner's report, `{}`, cannot be read. {why}",
                path.display()
            ))
        })?;
        if found.is_empty() {
            return Err(unjudged(&format!(
                "The scanner's report, `{}`, holds no match, and `scanned` is asked where the scanner found one",
                path.display()
            )));
        }
        reported.extend(found);
    }
    let copy = text(&asked.stream, "The copy of the stream")?;
    let long = long::lines(&copy);
    let wanted: BTreeSet<usize> = reported
        .iter()
        .flat_map(|found| found.start..=found.end)
        .chain(long.iter().copied())
        .collect();
    let read = stream::read(&copy, &wanted);
    Ok(Placed {
        reported,
        long,
        read,
    })
}

/// Adds `lines` to the run's summary.
fn summarised(system: &dyn System, summary: &Path, lines: &[String]) -> Result<(), Outcome> {
    let already = system.read(summary).unwrap_or_default();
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
        })
}

/// Places what the scanner reported, and returns the notes of a run in which
/// the change adds none of it, with what the run is told of each line of
/// the stream that is longer than the scanner can be relied on in. Where a
/// summary is given, each finding and each note is written to it too.
///
/// # Errors
///
/// Returns the outcome to print instead: a finding for each match of which
/// the change adds a line, or the failure that stopped the placing.
pub fn judge(system: &dyn System, asked: &Asked) -> Result<Vec<String>, Outcome> {
    let Placed {
        reported,
        long,
        read,
    } = placed(system, asked)?;
    let unnamed: BTreeSet<&str> = reported
        .iter()
        .flat_map(|found| found.start..=found.end)
        .filter_map(|line| read.placed.get(&line).and_then(Option::as_ref))
        .filter_map(|place| match &place.part {
            Part::Named(file) => Some(file.as_str()),
            Part::Added(..)
            | Part::Removed(..)
            | Part::Kept(..)
            | Part::Above(_)
            | Part::Unread(_)
            | Part::Shown => None,
        })
        .collect();
    let (mut findings, mut notes) = (Vec::new(), Vec::new());
    for found in &reported {
        let mut span = Vec::new();
        for line in found.start..=found.end {
            let place = read.placed.get(&line).and_then(Option::as_ref);
            span.push(place.ok_or_else(|| {
                unjudged(&format!(
                    "The scanner's report names line {line} of the stream, and the copy at `{}` holds no such line of a commit",
                    asked.stream.display()
                ))
            })?);
        }
        match (span.iter().find(|place| read.adds(place)), span.first()) {
            (Some(place), _) => findings.push(finding(found, place, &unnamed)),
            (None, Some(first)) => {
                let why = if read.takes(first) { PARENT } else { BASE };
                notes.push(note(found, first, why, &unnamed));
            }
            (None, None) => {}
        }
    }
    findings.sort();
    findings.dedup();
    notes.sort();
    notes.dedup();
    let beside = long::notes(&read, &long, &unnamed);
    if let Some(summary) = &asked.summary {
        let mut lines = Vec::new();
        if !reported.is_empty() {
            lines.push(said(findings.len(), notes.len()));
        }
        lines.extend(findings.iter().map(|finding| format!("- {finding}")));
        lines.extend(
            notes
                .iter()
                .chain(&beside)
                .map(|note| format!("- note: {note}")),
        );
        if !lines.is_empty() {
            summarised(system, summary, &lines)?;
        }
    }
    if findings.is_empty() {
        notes.extend(beside);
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
            "The secret scanner matched {notes} place(s), none of which the change adds: each is a line that it removes or leaves as it was, or that a merge takes from a parent."
        )
    }
}
