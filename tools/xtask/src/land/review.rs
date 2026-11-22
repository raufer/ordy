// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fifth reason: the record that each review leaves under `## Review`,
//! in the form that `REVIEW.md` gives under "The record a review leaves".
//!
//! A record line is the first line of an item of the section's outer lists
//! ([`super::description::items`]), seven parts parted by ` · `:
//! `first`, `second` or `follow-up`; the depth, a word of lowercase
//! letters; `cap` and a number; a number and `lines`; `head` and ten
//! characters of a commit's id, in lowercase; the minutes, a number that
//! may hold one decimal point, and `min`; and the findings, `1 finding` or
//! `<n> findings`, then `: fixed <a>, declined <b>, deferred <c>`. A number
//! is digits alone. An item that opens as a record (`first · `,
//! `second · `, `follow-up · `) and is not in that form is a finding; any
//! other item is prose, such as an author's account of the findings, and
//! is not read. A line's findings are answered when the three counts add
//! up to them.

use crate::finding::Finding;

use super::description;
use super::judge::held_by;

/// The section that holds the records.
pub const SECTION: &str = "Review";

/// What parts a record line's parts.
const PART: &str = " · ";

/// The form, as a fix writes it out: `REVIEW.md`'s, which a test holds
/// equal to that file's.
pub const FORM: &str = "- <first|second|follow-up> · <depth> · cap <n> · <lines changed> lines · head <commit> · <minutes> min · <n> findings: fixed <a>, declined <b>, deferred <c>";

/// Names which review a record is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The first review of the pull request.
    First,
    /// An independent review of the whole change, by a reviewer that read
    /// none of it before.
    Second,
    /// A review that comes after a fix.
    FollowUp,
}

/// Holds one record line, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// Which review it is of.
    pub kind: Kind,
    /// How far the review went.
    pub depth: String,
    /// The most findings it was asked to report.
    pub cap: u64,
    /// How many lines the change held.
    pub lines: u64,
    /// The first ten characters of the commit it read.
    pub head: String,
    /// How long it ran, as written.
    pub minutes: String,
    /// How many findings it reported.
    pub findings: u64,
    /// How many were fixed.
    pub fixed: u64,
    /// How many were declined.
    pub declined: u64,
    /// How many were deferred.
    pub deferred: u64,
}

/// Reads `line` as a record line, or `None` when it is not one in the
/// form.
#[must_use]
pub fn record(line: &str) -> Option<Record> {
    let parts: Vec<&str> = line.split(PART).collect();
    let [kind, depth, cap, lines, head, minutes, counted] = parts.as_slice() else {
        return None;
    };
    let kind = match *kind {
        "first" => Kind::First,
        "second" => Kind::Second,
        "follow-up" => Kind::FollowUp,
        _ => return None,
    };
    let word = !depth.is_empty() && depth.bytes().all(|byte| byte.is_ascii_lowercase());
    let head = head.strip_prefix("head ")?;
    let commit = head.len() == 10
        && head
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    let minutes = minutes.strip_suffix(" min")?;
    if !word || !commit || !decimal(minutes) {
        return None;
    }
    let (found, answered) = counted.split_once(": ")?;
    let (findings, noun) = found.split_once(' ')?;
    let findings = number(findings)?;
    let wanted = if findings == 1 { "finding" } else { "findings" };
    if noun != wanted {
        return None;
    }
    let answers: Vec<&str> = answered.split(", ").collect();
    let [fixed, declined, deferred] = answers.as_slice() else {
        return None;
    };
    Some(Record {
        kind,
        depth: (*depth).to_owned(),
        cap: number(cap.strip_prefix("cap ")?)?,
        lines: number(lines.strip_suffix(" lines")?)?,
        head: head.to_owned(),
        minutes: minutes.to_owned(),
        findings,
        fixed: number(fixed.strip_prefix("fixed ")?)?,
        declined: number(declined.strip_prefix("declined ")?)?,
        deferred: number(deferred.strip_prefix("deferred ")?)?,
    })
}

/// Returns each record line of the description's `## Review` that is in
/// the form, as it is written and as it reads, in the order of the lines;
/// none when it holds no such section.
#[must_use]
pub fn records(description: &str) -> Vec<(String, Record)> {
    description::items(description, SECTION)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|line| record(&line).map(|read| (line, read)))
        .collect()
}

/// Returns whether `line` opens as a record line does.
#[must_use]
pub fn opens_as_record(line: &str) -> bool {
    ["first", "second", "follow-up"].iter().any(|kind| {
        line.strip_prefix(kind)
            .is_some_and(|rest| rest.starts_with(PART))
    })
}

/// Returns the fifth reason's findings for pull request `number`, from its
/// description: no section, no record line, a line that opens as a record
/// and is not in the form, and a record whose findings are not all
/// answered, in the order of the lines.
#[must_use]
pub fn findings(number: u64, description: &str) -> Vec<Finding> {
    let Some(items) = description::items(description, SECTION) else {
        return vec![held_by(
            number,
            &format!("The description holds no section `## {SECTION}`."),
            &format!(
                "Add the section, with the line that each review left, in the form that `REVIEW.md` gives under \"The record a review leaves\": `{FORM}`."
            ),
        )];
    };
    let mut found = Vec::new();
    let mut records = 0_usize;
    for line in items.iter().filter(|line| opens_as_record(line)) {
        let Some(read) = record(line) else {
            found.push(held_by(
                number,
                &format!(
                    "The section `## {SECTION}` holds the line `{line}`, which opens as a record and is not in the form that `REVIEW.md` gives."
                ),
                &format!("Write it in that form: `{FORM}`."),
            ));
            continue;
        };
        records += 1;
        let answered = read
            .fixed
            .checked_add(read.declined)
            .and_then(|sum| sum.checked_add(read.deferred));
        if answered != Some(read.findings) {
            let answered = answered.map_or_else(|| "more".to_owned(), |sum| sum.to_string());
            found.push(held_by(
                number,
                &format!(
                    "The record `{line}` counts {} finding(s) and answers {answered}.",
                    read.findings
                ),
                "Give each finding its verdict, fixed, declined with its reason or deferred, as the skill `triaging-review` says, and write the counts that add up to the findings.",
            ));
        }
    }
    if records == 0 && found.is_empty() {
        found.push(held_by(
            number,
            &format!(
                "The section `## {SECTION}` holds no record line in the form that `REVIEW.md` gives."
            ),
            &format!(
                "Have the change reviewed against `REVIEW.md`, and add the line that the review leaves: `{FORM}`."
            ),
        ));
    }
    found
}

/// Reads a number: digits alone.
fn number(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Returns whether `text` is a number that may hold one decimal point
/// between digits.
fn decimal(text: &str) -> bool {
    match text.split_once('.') {
        Some((whole, part)) => number(whole).is_some() && number(part).is_some(),
        None => number(text).is_some(),
    }
}
