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
//! One stage, `source`, holds them. It reads every Rust file of each crate
//! that the change affects, each once, in every folder of the crate but
//! cargo's own target directory at the crate's root ([`walk`]), and every
//! Python file of the member when the change touches the member
//! ([`crate::stages::python::held::sources`]), through the tree's one reader
//! of syntax ([`crate::syntax`]): one run of ast-grep for both languages.
//! The two lints of tests judge every Rust file and, of the member, its
//! test files alone, as the member's own stages name them
//! ([`crate::stages::python::held::is_test`]); the two others judge every
//! file read.
//! A folder that lies deeper than the stage reads is its own finding,
//! `[source]`, so that no file goes unread in silence. Each lint says
//! beside its judgment what it reads and what a reader of syntax does not
//! see.
//!
//! No finding of this folder may be listed in `known.toml`: each is mended.

pub mod oracle;
pub mod scenario;
pub mod suppression;
pub mod unsafe_code;
pub mod walk;

use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::rules::listing;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::python::MEMBER;
use crate::stages::source::scenario::Language;
use crate::stages::{at_file, rust_decision};
use crate::syntax::scan::{self, Asked, Text};
use crate::syntax::{python, rust};
use crate::system::System;

/// The folder under the target directory that holds the copies of the texts
/// and the configuration.
pub const FOLDER: &str = "xtask/source";

/// The rules that ast-grep runs, in the order given to it.
pub const RULES: [&str; 15] = [
    rust::FILE,
    rust::TEST,
    rust::SCOPE,
    rust::ORACLE,
    rust::DOC,
    rust::UNSAFE,
    rust::LIFTED,
    rust::SILENCED,
    rust::UNFORMATTED,
    python::FILE,
    python::DEF,
    python::CLASS,
    python::ORACLE,
    python::DOC,
    python::SILENCED,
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
        let walked = walk::walk(context, system, &listing::crates(context));
        let mut outcome =
            Outcome::found(walked.deeper.iter().map(|folder| deeper(folder)).collect());
        let mut paths = walked.files;
        if context.change.touches(&format!("{MEMBER}/")) {
            let held = crate::stages::python::held::sources(context, system);
            paths.extend(held.iter().map(|file| format!("{MEMBER}/{file}")));
        }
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
            wanted: "its tests",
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
            let language = if holds_python(&text.copy) {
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
            outcome
                .findings
                .extend(unsafe_code::findings(&text.copy, &matches));
            outcome.findings.extend(suppression::findings(
                &text.copy, &matches, &text.text, language,
            ));
        }
        outcome
    }
}

/// Whether a file of this name is a Python source.
fn holds_python(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .is_some_and(|extension| extension == "py")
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
