// SPDX-License-Identifier: MIT OR Apache-2.0
//! Says when a change edits the rules that judge it.
//!
//! The change and its base are both asked under the rules as they read at
//! the head. So a rule that its own change weakens, or switches off, is
//! judged by no run: only a reading of the change judges it. When a change
//! touches `.perch/` or a rule's document, one note names each rule that
//! differs from the base's, so that a reader knows to look.

use std::collections::BTreeMap;
use std::path::Path;

use crate::changed::{Changed, git};
use crate::finding::ToolFailure;
use crate::semantic::change::based::exists;
use crate::semantic::rules::{self, FOLDER, Rule};
use crate::system::System;

/// What this file reads from git, as a failure of git names it.
const READING: &str = "the base's rule files";

/// Returns the note of a change that edits the rules: each rule of `rules`
/// that the base, the commit `from`, states otherwise or not at all, each
/// rule that the base alone states, and each whose document is among the
/// changed `paths`. `None` when the change touches no rule.
///
/// # Errors
///
/// Returns the failure of git when the base's rule files cannot be read.
pub fn note(
    system: &dyn System,
    root: &Path,
    from: &str,
    rules: &[Rule],
    paths: &[Changed],
) -> Result<Option<String>, ToolFailure> {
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
        return Ok(None);
    }
    let before = if own {
        at_base(system, root, from)?
    } else {
        rules.to_vec()
    };
    let mut edited: BTreeMap<&str, &str> = BTreeMap::new();
    for rule in &before {
        if !rules.iter().any(|now| now.id == rule.id) {
            edited.insert(&rule.id, "no longer read");
        }
    }
    for rule in rules {
        match before.iter().find(|was| was.id == rule.id) {
            None => edited.insert(&rule.id, "stated by the change"),
            Some(was) if !same(was, rule) => edited.insert(&rule.id, "its text"),
            Some(_) if sent(rule) => edited.insert(&rule.id, "its document"),
            Some(_) => None,
        };
    }
    if edited.is_empty() {
        return Ok(None);
    }
    let named: Vec<String> = edited
        .iter()
        .map(|(rule, what)| format!("`{rule}` ({what})"))
        .collect();
    Ok(Some(format!(
        "the change edits the rules: {}. The base is asked under the rules as they read now, so no run judges a rule that its own change weakens or switches off: read the change to `.perch/` and to each rule's document for that.",
        named.join(", ")
    )))
}

/// Whether two rules judge alike: every key of them is the same, wherever
/// each is stated.
fn same(a: &Rule, b: &Rule) -> bool {
    let placed = |rule: &Rule| Rule {
        file: String::new(),
        line: 0,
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
