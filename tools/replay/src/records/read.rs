// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a file of records: one record on each line, each read by the reader of the published format.

use std::collections::{BTreeMap, BTreeSet};

use formats::Record;

use super::module;
use crate::answers::lines;
use crate::{Answer, Answers, Commit, Judged, Unread};

/// Returns the answers that `record` gives at its commit: each rule's verdict, with the fingerprint of each finding of it, each name read as its module; or the sentence that says which rule has two findings that are one breach once read so.
fn answered(record: &Record) -> Result<Commit, String> {
    let mut rules = BTreeMap::new();
    for rule in &record.rules {
        let found: Vec<Vec<String>> = record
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
        let breaches: BTreeSet<Vec<String>> = found.iter().cloned().collect();
        if breaches.len() != found.len() {
            return Err(format!(
                "The rule `{}` has two findings that are one breach once their names are read as modules, as 4.4 of `docs/spec/record.md` reads them.",
                rule.id
            ));
        }
        let judged = Judged {
            verdict: rule.verdict,
            breaches,
            acyclic: false,
        };
        rules.insert(rule.id.clone(), Answer::Judged(judged));
    }
    Ok(Commit::Answered(rules))
}

/// Reads `text`, a file of records, into the answers of each commit.
///
/// Each line that holds something is one record, read by
/// [`Record::read`], which refuses a record of another version or one
/// that does not hold together; a line that holds nothing is no record.
/// Each name of a fingerprint is read as the module that it names
/// ([`module`]), the grain at which import-linter answers.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not a record of version 0, that
/// gives two findings of one rule that are one breach once their names are
/// read as modules, or that is a second record of a commit.
pub fn read(text: &str) -> Result<Answers, Unread> {
    let mut answers = Answers::new();
    for (number, line) in lines(text) {
        let record =
            Record::read(line).map_err(|refused| Unread::at(number, refused.to_string()))?;
        let commit = answered(&record).map_err(|said| Unread::at(number, said))?;
        if answers.insert(record.commit.clone(), commit).is_some() {
            return Err(Unread::at(
                number,
                format!("The commit `{}` has a second record.", record.commit),
            ));
        }
    }
    Ok(answers)
}
