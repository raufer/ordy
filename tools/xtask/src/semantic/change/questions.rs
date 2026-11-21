// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions of a change: each file that it edited and did not delete,
//! with the rules that cover it.
//!
//! A file that a rule covers is asked, or a finding of [`LINT`] says why it
//! is not: a link, which is never read through, and a file that does not
//! read as UTF-8 text. So is a rule whose document is named and is not
//! there, or is a link. The files under [`SPARED`] are put to no rule, and
//! no rule is put to its own document.

use crate::changed::Changed;
use crate::context::Context;
use crate::finding::Finding;
use crate::semantic::LINT;
use crate::semantic::ask::{Lacking, Put, Question, document};
use crate::semantic::rules::Rule;
use crate::stages::quoted;
use crate::system::System;

/// The folders whose files no rule is put to: the rules' own, and the
/// copies of other projects' files.
pub const SPARED: [&str; 2] = [".perch/", "upstream/"];

/// Returns the questions of the change, and a finding for each file and
/// each document that cannot be asked.
#[must_use]
pub fn questions<'r>(
    context: &Context,
    system: &dyn System,
    rules: &'r [Rule],
    paths: &[Changed],
) -> (Vec<Question<'r>>, Vec<Finding>) {
    let mut questions = Vec::new();
    let mut faults = Vec::new();
    for changed in paths {
        let path = &changed.path;
        if changed.deleted || SPARED.iter().any(|spared| path.starts_with(spared)) {
            continue;
        }
        let covering: Vec<&'r Rule> = rules.iter().filter(|rule| rule.covers(path)).collect();
        if covering.is_empty() {
            continue;
        }
        let ids: Vec<&str> = covering.iter().map(|rule| rule.id.as_str()).collect();
        let unasked = |what: &str, or: &str| {
            Finding::new(
                LINT,
                path,
                1,
                &format!("The file {what}, so it cannot be put to {}.", quoted(&ids)),
                &format!("Give each of those rules an `except` that spares the file{or}."),
            )
        };
        if system.is_link(&context.root.join(path)) {
            let what = "is a link, and a link is never read through";
            faults.push(unasked(what, ", or keep a file there"));
            continue;
        }
        let Ok(text) = system.read(&context.root.join(path)) else {
            let what = "cannot be read as UTF-8 text";
            faults.push(unasked(what, ", or write the file as UTF-8 text"));
            continue;
        };
        let mut puts = Vec::new();
        for rule in covering {
            match document(system, &context.root, rule, path) {
                Ok(document) => puts.push(Put { rule, document }),
                Err(Lacking::Nearest | Lacking::Itself) => {}
                Err(lacking @ (Lacking::Named(_) | Lacking::Link(_))) => {
                    faults.push(undocumented(rule, &lacking));
                }
            }
        }
        if !puts.is_empty() {
            questions.push(Question {
                path: path.clone(),
                text,
                puts,
            });
        }
    }
    (questions, faults)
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
        rule.line,
        &format!(
            "The rule `{}` sends the document `{named}` with each unit, and {why}.",
            rule.id
        ),
        "Set the rule's `context` to a path from the root that is a file of the tree, or to a file's name.",
    )
}
