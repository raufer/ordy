// SPDX-License-Identifier: MIT OR Apache-2.0
//! Says when a change edits the rules that judge it, or a file that a
//! labelled case names.
//!
//! The change and its base are both asked under the rules as they read at
//! the head. So a rule that its own change weakens, or switches off, is
//! judged by no run: only a reading of the change judges it. When a change
//! touches `.perch/` or a rule's document, one note names each rule that
//! differs from the base's, and says of each whether it gates, so that a
//! reader knows to look ([`notes`]). A rule that gates, and that the base
//! does not hold as one that gates, has a note of its own: a rule gates on
//! the maintainer's word, which no run can read from the tree, so it is no
//! finding, under either mode.
//!
//! A labelled case measures its rule on a text. When a change edits a file
//! that cases name, a note says so, with the count for each rule: the cases
//! are to be measured again ([`cased`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::changed::{Changed, git};
use crate::finding::ToolFailure;
use crate::semantic::cases::Case;
use crate::semantic::change::based::exists;
use crate::semantic::rules::{self, FOLDER, Rule};
use crate::stages::joined;
use crate::system::System;

/// What this file reads from git, as a failure of git names it.
const READING: &str = "the base's rule files";

/// Returns the notes of a change that edits the rules. The first names each
/// rule of `rules` that the base, the commit `from`, states otherwise or
/// not at all, with whether it gates, each rule that the base alone states,
/// and each whose document is among the changed `paths`. Each further one
/// names a rule that gates and that the base does not hold as one that
/// gates. None when the change touches no rule.
///
/// # Errors
///
/// Returns the failure of git when the base's rule files cannot be read.
pub fn notes(
    system: &dyn System,
    root: &Path,
    from: &str,
    rules: &[Rule],
    paths: &[Changed],
) -> Result<Vec<String>, ToolFailure> {
    let sent = |rule: &Rule| {
        rule.context.as_ref().is_some_and(|named| {
            paths.iter().any(|changed| {
                let name = changed.path.rsplit('/').next();
                changed.path == *named || (!named.contains('/') && name == Some(named))
            })
        })
    };
    let own = paths
        .iter()
        .any(|changed| changed.path.starts_with(".perch/"));
    if !own && !rules.iter().any(sent) {
        return Ok(Vec::new());
    }
    let before = if own {
        at_base(system, root, from)?
    } else {
        rules.to_vec()
    };
    let mut edited: BTreeMap<&str, String> = BTreeMap::new();
    for rule in &before {
        if !rules.iter().any(|now| now.id == rule.id) {
            edited.insert(&rule.id, "no longer read".to_owned());
        }
    }
    let mut gating = Vec::new();
    for rule in rules {
        let was = before.iter().find(|was| was.id == rule.id);
        let what = match was {
            None => "stated by the change",
            Some(was) if !same(was, rule) => "its text",
            Some(_) if sent(rule) => "its document",
            Some(_) => continue,
        };
        let gates = if rule.gates { "it gates" } else { "advice" };
        edited.insert(&rule.id, format!("{what}; {gates}"));
        if rule.gates && !was.is_some_and(|was| was.gates) {
            gating.push(format!(
                "the rule `{}` gates from this change: the base does not hold it as a rule that gates. A rule gates on the maintainer's word, which no run reads from the tree, so this is no finding: a reader of the change judges it.",
                rule.id
            ));
        }
    }
    if edited.is_empty() {
        return Ok(Vec::new());
    }
    let named: Vec<String> = edited
        .iter()
        .map(|(rule, what)| format!("`{rule}` ({what})"))
        .collect();
    let mut notes = vec![format!(
        "the change edits the rules: {}. The base is asked under the rules as they read now, so no run judges a rule that its own change weakens or switches off: read the change to `.perch/` and to each rule's document for that.",
        named.join(", ")
    )];
    notes.extend(gating);
    Ok(notes)
}

/// Returns the note of a change that edits a file that labelled cases name:
/// how many files, and how many of the `cases` of each rule name one of the
/// changed `paths`. `None` when it edits none.
#[must_use]
pub fn cased(cases: &[Case], paths: &[Changed]) -> Option<String> {
    let mut files = BTreeSet::new();
    let mut counted: BTreeMap<&str, usize> = BTreeMap::new();
    for case in cases {
        if paths.iter().any(|changed| changed.path == case.path) {
            files.insert(case.path.as_str());
            *counted.entry(&case.rule).or_default() += 1;
        }
    }
    if files.is_empty() {
        return None;
    }
    let named: Vec<String> = counted
        .iter()
        .map(|(rule, cases)| format!("{cases} of `{rule}`"))
        .collect();
    Some(format!(
        "the change edits {} file(s) that labelled cases name, {}: a case measures its rule on the text as it read, so measure each of those rules again, with `cargo xtask semantic --calibrate`.",
        files.len(),
        joined(&named)
    ))
}

/// Whether two rules judge alike: every key of them is the same, wherever
/// each is stated.
fn same(a: &Rule, b: &Rule) -> bool {
    let placed = |rule: &Rule| Rule {
        file: String::new(),
        line: 0,
        where_line: 0,
        context_line: 0,
        ..rule.clone()
    };
    placed(a) == placed(b)
}

/// The rules that read at the commit `from`; none when it is not there.
fn at_base(system: &dyn System, root: &Path, from: &str) -> Result<Vec<Rule>, ToolFailure> {
    if !exists(system, root, from) {
        return Ok(Vec::new());
    }
    let folder = format!("{FOLDER}/");
    let listed = git(
        system,
        root,
        &["ls-tree", "-z", "--name-only", from, "--", &folder],
        READING,
    )?;
    let mut before = Vec::new();
    for path in listed.stdout.split('\0') {
        let directly = path.strip_prefix(&folder).is_some_and(|name| {
            !name.contains('/') && Path::new(name).extension().is_some_and(|end| end == "yaml")
        });
        if directly {
            let shown = format!("{from}:./{path}");
            let text = git(system, root, &["show", &shown], READING)?.stdout;
            before.extend(rules::parse(path, &text).0);
        }
    }
    Ok(before)
}
