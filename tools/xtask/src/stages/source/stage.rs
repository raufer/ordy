// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `source`: what it reads, the rules it sends to the reader of
//! syntax in one run, and the findings of each lint over each text read.

use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::rules::listing;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::guides::tree::{self, Tree};
use crate::stages::python::MEMBER;
use crate::stages::source::scenario::Language;
use crate::stages::source::walk::Target;
use crate::stages::source::{
    entry, followed, oracle, root, scenario, suppression, unsafe_code, walk,
};
use crate::stages::{at_file, rust_decision};
use crate::syntax::scan::{self, Asked, Text};
use crate::syntax::{python, rust};
use crate::system::System;

/// The folder under the target directory that holds the copies of the texts
/// and the configuration.
pub const FOLDER: &str = "xtask/source";

/// The rules that ast-grep runs, in the order given to it.
pub const RULES: [&str; 22] = [
    rust::FILE,
    rust::TEST,
    rust::SCOPE,
    rust::ORACLE,
    rust::DOC,
    rust::UNSAFE,
    rust::LIFTED,
    rust::SILENCED,
    rust::HIDDEN,
    rust::UNFORMATTED,
    rust::INCLUDE,
    rust::RENAMED,
    rust::PATHED,
    rust::DOCLINE,
    rust::ROOT,
    python::FILE,
    python::DEF,
    python::CLASS,
    python::ORACLE,
    python::DOC,
    python::SILENCED,
    python::ADDRESSED,
];

/// Returns the rules of [`RULES`] as the one text that ast-grep takes, the
/// rule of a root naming each of `sources` too ([`rust::root`]).
#[must_use]
pub fn rules(sources: &[String]) -> String {
    let named = rust::root(sources);
    let rules: Vec<&str> = RULES
        .iter()
        .map(|rule| {
            if *rule == rust::ROOT {
                named.as_str()
            } else {
                rule
            }
        })
        .collect();
    crate::syntax::set(&rules)
}

/// The lints of the tree's own source that read its syntax.
#[derive(Clone, Copy, Debug)]
pub struct Source;

impl Stage for Source {
    fn name(&self) -> &'static str {
        "source"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        if context.change.touches(&format!("{MEMBER}/")) {
            return Decision::Run;
        }
        match rust_decision(context) {
            Decision::Run => Decision::Run,
            Decision::Skip(_) => Decision::Skip(context.change.untouched(
                "no Rust crate, no file of the workspace's build and nothing under `python/`",
            )),
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let judged = listing::crates(context);
        let walked = walk::walk(context, system, &judged);
        let mut found: Vec<Finding> = walked.deeper.iter().map(|folder| deeper(folder)).collect();
        found.extend(followed::findings(context));
        found.extend(entry::built(context, system, &judged));
        let mut outcome = Outcome::found(found);
        let mut paths = walked.files;
        if context.change.touches(&format!("{MEMBER}/")) {
            match member(context, system) {
                Ok(held) => paths.extend(held),
                Err(failed) => {
                    outcome.failures.push(failed);
                    return outcome;
                }
            }
        }
        let crates = folders(context, system);
        let mut texts = Vec::new();
        for path in paths {
            match system.read(&context.root.join(&path)) {
                Ok(text) => texts.push(Text {
                    shown: format!("`{path}`"),
                    copy: path,
                    text,
                }),
                Err(why) => outcome.failures.push(ToolFailure::new(
                    "xtask",
                    &format!("The file `{path}` cannot be read: {why}"),
                    &format!("Make `{path}` readable, and run `cargo xtask verify` again."),
                )),
            }
        }
        let rules = rules(&root::sources(context));
        let asked = Asked {
            folder: FOLDER,
            rules: &rules,
            wanted: "its source",
        };
        let scanned = match scan::scan(context, system, &asked, &texts) {
            Ok(scanned) => scanned,
            Err(failed) => {
                outcome.failures.extend(failed.failures);
                return outcome;
            }
        };
        outcome.failures.extend(scanned.failures);
        for (text, matches) in texts.iter().zip(scanned.read) {
            let Some(matches) = matches else {
                continue;
            };
            let language = if crate::stages::python::held::is_source(&text.copy) {
                Language::Python
            } else {
                Language::Rust
            };
            if language == Language::Rust || crate::stages::python::held::is_test(&text.copy) {
                outcome
                    .findings
                    .extend(oracle::findings(&text.copy, &matches));
                outcome.findings.extend(scenario::findings(
                    &text.copy, &matches, &text.text, language,
                ));
            }
            if language == Language::Rust {
                let (own, target) = owner(&crates, &text.copy);
                outcome.findings.extend(entry::findings(
                    &text.copy, own, target, &matches, &text.text,
                ));
                outcome
                    .findings
                    .extend(root::findings(&text.copy, &matches));
            }
            outcome
                .findings
                .extend(unsafe_code::findings(&text.copy, &matches, &text.text));
            outcome.findings.extend(suppression::findings(
                &text.copy, &matches, &text.text, language,
            ));
        }
        outcome
    }
}

/// Returns every Python file and stub of the member that git holds, from
/// the root: a file that git ignores is none of the member's.
///
/// # Errors
///
/// Returns git's failure when, inside a repository, it does not list what
/// it ignores.
fn member(context: &Context, system: &dyn System) -> Result<Vec<String>, ToolFailure> {
    let tree = Tree {
        ignored: tree::ignored(context, system)?,
        ..Tree::default()
    };
    Ok(crate::stages::python::held::sources(context, system)
        .iter()
        .map(|file| format!("{MEMBER}/{file}"))
        .filter(|path| !tree.ignores(path))
        .collect())
}

/// The folder of each crate of the workspace, from the root, and empty for
/// a crate at the root, with whether cargo's own target directory stands
/// at the crate's root.
fn folders(context: &Context, system: &dyn System) -> Vec<(String, Target)> {
    context
        .packages
        .iter()
        .map(|package| {
            let folder = package
                .manifest
                .trim_end_matches("Cargo.toml")
                .trim_end_matches('/');
            let target = walk::target(system, &context.root.join(folder));
            (folder.to_owned(), target)
        })
        .collect()
}

/// The crate that holds the file at `path`: the longest folder of `crates`,
/// each from the root, that the path lies in, with what stands at its root
/// under the name `target`; an empty folder with no target directory of
/// cargo's when no crate holds it.
pub(super) fn owner<'a>(crates: &'a [(String, Target)], path: &str) -> (&'a str, Target) {
    crates
        .iter()
        .filter(|(folder, _)| folder.is_empty() || path.starts_with(&format!("{folder}/")))
        .max_by_key(|(folder, _)| folder.len())
        .map_or(("", Target::Source), |(folder, target)| {
            (folder.as_str(), *target)
        })
}

/// The stage's own finding for a folder that lies deeper than it reads.
fn deeper(folder: &str) -> Finding {
    at_file(
        "source",
        folder,
        &format!(
            "The folder lies more than {} folders below the root of its crate, deeper than the stage `source` reads, so the tests in its files are not judged.",
            walk::DEPTH
        ),
        "Move its files nearer the root of the crate.",
    )
}
