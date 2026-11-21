// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds what a rule states against the tree, with no far side.
//!
//! A rule that reads nothing judges nothing, and no run says so. So each of
//! these is a finding of [`LINT`], whenever the rule files are read:
//!
//! - a rule whose `context` names a path from the root where no file is, or
//!   where a link is: at the line of its `context`;
//! - a rule over a part's language, one whose id opens with [`LANGUAGE`],
//!   that states no document, or one of whose documents holds no
//!   `## Language` section, as the parser of the hubs reads its headings:
//!   such a rule reads the language that a hub states, and a page without
//!   one gives it nothing to hold a file to;
//! - a rule that covers no tracked file, the files that no rule is put to
//!   left out ([`SPARED`]): at the line of its `where`.
//!
//! The tracked files are asked of git once ([`tracked`]). A document that
//! is named by a file's name alone is the nearest of that name above each
//! file, so a rule over a part's language is held to each one that a
//! tracked file it covers would be sent with.

use std::collections::BTreeSet;
use std::path::Path;

use crate::changed::git;
use crate::finding::{Finding, ToolFailure};
use crate::rules::tracked::TRACKED;
use crate::semantic::LINT;
use crate::semantic::ask::{Lacking, document};
use crate::semantic::change::SPARED;
use crate::semantic::rules::Rule;
use crate::stages::guides::markdown;
use crate::system::System;

/// What opens the id of a rule over a part's language.
pub const LANGUAGE: &str = "LANG-";

/// The section of a hub that states its part's language.
const SECTION: &str = "Language";

/// What to do about a rule over a part's language that reads no language.
const HUB: &str = "Set the rule's `context` to the hub that states the part's language, by its path from the root, or give that hub its `## Language` section.";

/// Returns every tracked path of the repository at `root`.
///
/// # Errors
///
/// Returns the failure of git when it cannot list them.
pub fn tracked(system: &dyn System, root: &Path) -> Result<Vec<String>, ToolFailure> {
    let listed = git(system, root, &TRACKED, "the tracked files")?;
    let paths = listed.stdout.split('\0').filter(|path| !path.is_empty());
    Ok(paths.map(str::to_owned).collect())
}

/// Returns a finding for each of `rules` that reads nothing of the tree at
/// `root`, whose tracked paths are `tracked`.
#[must_use]
pub fn faults(
    system: &dyn System,
    root: &Path,
    rules: &[Rule],
    tracked: &[String],
) -> Vec<Finding> {
    let mut faults = Vec::new();
    for rule in rules {
        let spared = |path: &&str| !SPARED.iter().any(|spared| path.starts_with(spared));
        let covered: Vec<&str> = (tracked.iter().map(String::as_str))
            .filter(spared)
            .filter(|path| rule.covers(path))
            .collect();
        if covered.is_empty() {
            faults.push(Finding::new(
                LINT,
                &rule.file,
                rule.where_line,
                &format!(
                    "The rule `{}` covers no tracked file, so it is put to nothing.",
                    rule.id
                ),
                "Correct the rule's `where` and its `except`, so that it covers the files that it is to judge; no rule is put to a file under `.perch/` or `upstream/`.",
            ));
        }
        let named = rule.context.as_deref();
        if let Some(Err(lacking @ (Lacking::Named(_) | Lacking::Link(_)))) = (named)
            .filter(|named| named.contains('/'))
            .map(|_| document(system, root, rule, ""))
        {
            faults.push(undocumented(rule, &lacking));
        }
        if rule.id.starts_with(LANGUAGE) {
            faults.extend(unspoken(system, root, rule, &covered));
        }
    }
    faults
}

/// The findings of `rule`, a rule over a part's language, that reads no
/// language: it states no document, or a document that it would send with
/// one of the files it `covered` holds no section of that name.
fn unspoken(system: &dyn System, root: &Path, rule: &Rule, covered: &[&str]) -> Vec<Finding> {
    let said = |what: &str| {
        let message = format!(
            "The rule `{}` is a rule over a part's language, by its id, and {what}.",
            rule.id
        );
        Finding::new(LINT, &rule.file, rule.context_line, &message, HUB)
    };
    if rule.context.is_none() {
        return vec![said(
            "states no `context`, so it has no hub to read a language from",
        )];
    }
    let sent: BTreeSet<(String, String)> = (covered.iter())
        .filter_map(|path| document(system, root, rule, path).ok().flatten())
        .collect();
    let silent = |text: &str| {
        let headings = markdown::read(text).headings;
        !(headings.iter()).any(|heading| heading.level == 2 && heading.title == SECTION)
    };
    (sent.iter())
        .filter(|(_, text)| silent(text))
        .map(|(at, _)| {
            said(&format!(
                "its document `{at}` holds no `## {SECTION}` section"
            ))
        })
        .collect()
}

/// The finding of `rule`, whose document cannot be sent.
#[must_use]
pub fn undocumented(rule: &Rule, lacking: &Lacking) -> Finding {
    let (named, why) = match lacking {
        Lacking::Named(named) => (named.as_str(), "no such file is in the tree"),
        Lacking::Link(named) => (
            named.as_str(),
            "it is a link, or lies under one, and a link is never read through",
        ),
        Lacking::Nearest | Lacking::Itself => ("", "no folder above the unit holds one"),
    };
    Finding::new(
        LINT,
        &rule.file,
        rule.context_line,
        &format!(
            "The rule `{}` sends the document `{named}` with each unit, and {why}.",
            rule.id
        ),
        "Set the rule's `context` to a path from the root that is a file of the tree, or to a file's name.",
    )
}
