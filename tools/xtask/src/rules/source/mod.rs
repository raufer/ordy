// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the lints that read the syntax of the tree's own source: every test has an oracle, and every test states its scenario.
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `TEST-017` | a test function holds an oracle | [`oracle`] |
//! | `TEST-005` | a test's doc holds its three parts, in their order | [`scenario`] |
//!
//! One stage, `source`, holds them. It reads every Rust file of each crate
//! that the change affects, and every test file of the Python member when
//! the change touches the member, through the tree's one reader of syntax
//! ([`crate::syntax`]): one run of ast-grep for both languages. A Python
//! test file is one that pytest reads by its default, `test_*.py` or
//! `*_test.py`. Each lint says beside its judgment what it reads and what a
//! reader of syntax does not see.
//!
//! No finding of this folder may be listed in `known.toml`: each is mended.

pub mod oracle;
pub mod scenario;

use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::rules::listing;
use crate::rules::source::scenario::Language;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::python::MEMBER;
use crate::stages::rust_decision;
use crate::syntax::scan::{self, Asked, Text};
use crate::syntax::{python, rust};
use crate::system::System;

/// The folder under the target directory that holds the copies of the texts
/// and the configuration.
pub const FOLDER: &str = "xtask/source";

/// The rules that ast-grep runs, in the order given to it.
pub const RULES: [&str; 11] = [
    rust::FILE,
    rust::TEST,
    rust::SCOPE,
    rust::ORACLE,
    rust::EXPECTED,
    rust::DOC,
    python::FILE,
    python::DEF,
    python::CLASS,
    python::ORACLE,
    python::DOC,
];

/// How deep the member's folders are read, so that a link that leads back
/// into the tree ends the walk.
const DEPTH: usize = 64;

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
        let mut outcome = Outcome::default();
        let mut paths = Vec::new();
        for own in listing::crates(context) {
            for folder in listing::read(system, &context.root, &own) {
                paths.extend(folder.sources.iter().map(|name| folder.entry(name)));
            }
        }
        if context.change.touches(&format!("{MEMBER}/")) {
            paths.extend(member_tests(context, system));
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
            outcome
                .findings
                .extend(oracle::findings(&text.copy, &matches));
            outcome.findings.extend(scenario::findings(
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

/// Returns the test files of the Python member, from the root, sorted: each
/// file that pytest reads by its default, in a folder of the member whose
/// name opens with no dot.
fn member_tests(context: &Context, system: &dyn System) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![(context.root.join(MEMBER), 0)];
    while let Some((folder, depth)) = pending.pop() {
        for entry in system.list(&folder) {
            let Some(name) = entry.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if crate::upstream::test_file(name) {
                found.push(crate::finding::relative(
                    &entry.to_string_lossy(),
                    &context.root,
                ));
            } else if !name.starts_with('.') && !name.contains('.') && depth < DEPTH {
                pending.push((entry.clone(), depth + 1));
            }
        }
    }
    found.sort();
    found
}
