// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a file of records: one record on each line, each read by the reader of the published format.

use std::collections::{BTreeMap, BTreeSet};

use formats::{Hop, Record};

use super::{is_file, module, refused};
use crate::answers::{lines, within};
use crate::{Answer, Answers, Commit, Judged, Proof, Unread};

/// How a finding names its member.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    /// By a file's path, one that ends `.py` or `.pyi`: the member is that file.
    File,
    /// By a unit's name, or a dotted name: the member may hold several files.
    Unit,
}

/// Returns the proof that `chain`, a finding's hops, is of the breach `names`, whose member is named as `member` says, or none for a finding with no hop.
///
/// A chain is valid, as 8.15 of `docs/spec/record.md` states, when each
/// hop's `imports` is the next hop's `file`, its first hop's `file` is the
/// finding's first name, or a file beneath it where that name is a unit's,
/// and its last hop's `imports` is the finding's second name, each read as
/// its module. A valid chain of one hop is a direct import, a longer one a
/// chain by its length, and one that is not valid is broken.
fn proof(names: &[String], member: Member, chain: &[Hop]) -> Option<Proof> {
    let (first, last) = (chain.first()?, chain.last()?);
    let (from, to) = (module(&first.file), module(&last.imports));
    let joins = chain
        .iter()
        .zip(chain.iter().skip(1))
        .all(|(hop, next)| module(&hop.imports) == module(&next.file));
    let starts = |name: &String| match member {
        Member::File => *name == from,
        Member::Unit => within(&from, name),
    };
    let runs = matches!(names, [name, reached] if starts(name) && *reached == to);
    Some(if !joins || !runs {
        Proof::Broken
    } else if chain.len() == 1 {
        Proof::Direct(vec![from, to])
    } else {
        Proof::Chain(chain.len())
    })
}

/// Returns the answers that `record` gives at its commit: each rule's verdict, with the fingerprint of each finding of it, each name read as its module, and the proof that each finding's chain is; findings that name one pair of modules are one breach, whose proofs are theirs together.
fn answered(record: &Record) -> Commit {
    let mut rules = BTreeMap::new();
    for rule in &record.rules {
        let (mut breaches, mut units) = (BTreeSet::new(), BTreeSet::new());
        let mut proofs: BTreeMap<Vec<String>, BTreeSet<Proof>> = BTreeMap::new();
        for finding in record
            .findings
            .iter()
            .filter(|finding| finding.code == rule.id)
        {
            let names: Vec<String> = finding
                .fingerprint
                .iter()
                .map(String::as_str)
                .map(module)
                .collect();
            let member = match finding.fingerprint.first() {
                Some(name) if !is_file(name) => Member::Unit,
                Some(_) | None => Member::File,
            };
            if let Some(proof) = proof(&names, member, &finding.chain) {
                proofs.entry(names.clone()).or_default().insert(proof);
            }
            if member == Member::Unit {
                units.insert(names.clone());
            }
            breaches.insert(names);
        }
        let judged = Judged {
            verdict: rule.verdict,
            breaches,
            proofs,
            units,
            acyclic: false,
        };
        rules.insert(rule.id.clone(), Answer::Judged(judged));
    }
    Commit::Answered(rules)
}

/// Returns the first name of `record` that is not read as one module, of a finding's fingerprint or of a hop's two files, with why.
fn unnamed(record: &Record) -> Option<(&str, &'static str)> {
    record.findings.iter().find_map(|finding| {
        let hops = finding.chain.iter();
        let names = finding
            .fingerprint
            .iter()
            .chain(hops.flat_map(|hop| [&hop.file, &hop.imports]));
        names
            .map(String::as_str)
            .find_map(|name| refused(name).map(|why| (name, why)))
    })
}

/// Reads `text`, a file of records, into the answers of each commit.
///
/// Each line that holds something is one record, read by
/// [`Record::read`], which refuses a record of another version or one
/// that does not hold together; a line that holds nothing is no record.
/// Each name of a fingerprint is read as the module that it names
/// ([`module`]), so that two findings that name one pair of modules, as a
/// file and its stub do, are one breach. A finding's chain is read as the
/// proof that it is: a direct import, a chain by its length, or hops that
/// are no chain between the finding's two names. A finding whose first
/// name is no file's path names its member by a unit's name.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not a record of version 0,
/// that holds a name which is not read as one module ([`refused`]), or
/// that is a second record of a commit.
pub fn read(text: &str) -> Result<Answers, Unread> {
    let mut answers = Answers::new();
    for (number, line) in lines(text) {
        let record =
            Record::read(line).map_err(|refused| Unread::at(number, refused.to_string()))?;
        if let Some((name, why)) = unnamed(&record) {
            return Err(Unread::at(
                number,
                format!("The record names `{name}`, which is not read as a module: {why}."),
            ));
        }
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
