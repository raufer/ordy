// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a file of records: one record on each line, each read by the reader of the published format.

use std::collections::{BTreeMap, BTreeSet};

use formats::Record;

use super::module;
use crate::answers::lines;
use crate::{Answer, Answers, Commit, Judged, Unread};

/// Returns the answers that `record` gives at its commit: each rule's verdict, with the fingerprint of each finding of it, each name read as its module; findings that name one pair of modules are one breach, at the grain at which import-linter answers.
fn answered(record: &Record) -> Commit {
    let mut rules = BTreeMap::new();
    for rule in &record.rules {
        let breaches: BTreeSet<Vec<String>> = record
            .findings
            .iter()
            .filter(|finding| finding.code == rule.id)
            .map(|finding| {
                finding
                    .fingerprint
                    .iter()
                    .map(String::as_str)
                    .map(module)
                    .collect()
            })
            .collect();
        let judged = Judged {
            verdict: rule.verdict,
            breaches,
            acyclic: false,
        };
        rules.insert(rule.id.clone(), Answer::Judged(judged));
    }
    Commit::Answered(rules)
}

/// Reads `text`, a file of records, into the answers of each commit.
///
/// Each line that holds something is one record, read by
/// [`Record::read`], which refuses a record of another version or one
/// that does not hold together; a line that holds nothing is no record.
/// Each name of a fingerprint is read as the module that it names
/// ([`module`]), the grain at which import-linter answers, so that two
/// findings that name one pair of modules, as a file and its stub do, are
/// one breach.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not a record of version 0, or
/// that is a second record of a commit.
pub fn read(text: &str) -> Result<Answers, Unread> {
    let mut answers = Answers::new();
    for (number, line) in lines(text) {
        let record =
            Record::read(line).map_err(|refused| Unread::at(number, refused.to_string()))?;
        if answers
            .insert(record.commit.clone(), answered(&record))
            .is_some()
        {
            return Err(Unread::at(
                number,
                format!("The commit `{}` has a second record.", record.commit),
            ));
        }
    }
    Ok(answers)
}
