// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the lints that read the syntax of the tree's own source: a test's oracle and its scenario, the word `unsafe`, and a suppression's form.
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `TEST-017` | a test function holds an oracle | [`oracle`] |
//! | `TEST-005` | a test's doc holds its three parts, in their order | [`scenario`] |
//! | `UNSAFE-001` | `unsafe` appears nowhere, and nothing lowers its refusal | [`unsafe_code`] |
//! | `LINTS-002` | a suppression names its lint and its reason, in place, in one form | [`suppression`] |
//!
//! One stage, `source`, holds them, through the tree's one reader of syntax
//! ([`crate::syntax`]): one run of ast-grep for both languages.
//!
//! **What it reads.** Every Rust file of each crate that the change
//! affects, each once, in every folder of the crate but cargo's own target
//! directory at the crate's root ([`walk`]). And, when the change touches
//! the Python member, every Python file and stub of the member that git
//! holds, tracked or not: a file that git ignores, as a virtual
//! environment's are, is none of the member's
//! ([`crate::stages::python::held::sources`],
//! [`crate::stages::guides::tree::ignored`]). The two lints of tests judge
//! every Rust file and, of the member, its test files alone, as the
//! member's own stages name them
//! ([`crate::stages::python::held::is_test`]); the two others judge every
//! file read.
//!
//! **What it does not read.** A Rust or Python file outside a crate of the
//! workspace and outside the member: the copies under `upstream/`, which
//! are other projects' files; a file under `docs/`; and a folder under
//! `tools/` that is no member of the workspace.
//!
//! **Its own findings, `[source]`,** so that no code goes unread in
//! silence: a folder that lies deeper than the stage reads; code that the
//! compiler reads from a file the stage does not, into a crate or into a
//! doc test, the source of a target and of a build script among it; a
//! `use` that gives the attribute `test`, or a macro that a reader follows,
//! another name, under which neither would be followed ([`entry`]); and a
//! file that a crate reads by a path that the reader of what a crate reads
//! cannot follow ([`followed`]). Each lint says beside its judgment what
//! it reads and what a reader of syntax does not see.
//!
//! No finding of this folder may be listed in `known.toml`: each is mended.

pub mod doctest;
pub mod entry;
pub mod fence;
pub mod followed;
pub mod oracle;
pub mod scenario;
pub mod suppression;
pub mod unsafe_code;
pub mod walk;

use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::rules::listing;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::guides::tree::{self, Tree};
use crate::stages::python::MEMBER;
use crate::stages::source::scenario::Language;
use crate::stages::source::walk::Target;
use crate::stages::{at_file, rust_decision};
use crate::syntax::scan::{self, Asked, Text};
use crate::syntax::{python, rust};
use crate::system::System;

/// The folder under the target directory that holds the copies of the texts
/// and the configuration.
pub const FOLDER: &str = "xtask/source";

/// The rules that ast-grep runs, in the order given to it.
pub const RULES: [&str; 21] = [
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
    python::FILE,
    python::DEF,
    python::CLASS,
    python::ORACLE,
    python::DOC,
    python::SILENCED,
    python::ADDRESSED,
];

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
        let rules = crate::syntax::set(&RULES);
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
fn owner<'a>(crates: &'a [(String, Target)], path: &str) -> (&'a str, Target) {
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

#[cfg(test)]
mod tests {
    use super::{Target, owner};

    /// A file belongs to the innermost crate whose folder holds it.
    ///
    /// Scenario: the folders of four crates, one of them inside another and
    /// one at the root, the inner one and the one at the root with cargo's
    /// own target directory; then the same without the crate at the root.
    /// Files are asked for: one of the inner crate, one of the outer, one
    /// in a folder whose name only opens like the outer crate's, and one in
    /// no crate's folder.
    ///
    /// Expected behavior:
    /// - the file of the inner crate is the inner crate's, and the outer
    ///   crate's file its own, each with what its crate says of its target
    ///   directory;
    /// - the file in the folder of a like name is the root crate's, and no
    ///   crate's where no crate is at the root, as is the file in no
    ///   crate's folder: no crate, and no target directory.
    #[test]
    fn a_file_belongs_to_the_innermost_crate_whose_folder_holds_it() {
        let crates = [
            ("tools/xtask".to_owned(), Target::Source),
            ("tools/xtask/inner".to_owned(), Target::Cargo),
            ("crates/formats".to_owned(), Target::Source),
            (String::new(), Target::Cargo),
        ];
        let below: Vec<(String, Target)> = crates.iter().take(3).cloned().collect();

        assert_eq!(
            owner(&crates, "tools/xtask/inner/src/lib.rs"),
            ("tools/xtask/inner", Target::Cargo)
        );
        assert_eq!(
            owner(&crates, "tools/xtask/src/lib.rs"),
            ("tools/xtask", Target::Source)
        );
        assert_eq!(
            owner(&crates, "tools/xtaskly/src/lib.rs"),
            ("", Target::Cargo)
        );
        assert_eq!(
            owner(&below, "tools/xtaskly/src/lib.rs"),
            ("", Target::Source)
        );
        assert_eq!(owner(&below, "docs/probe.rs"), ("", Target::Source));
    }
}
