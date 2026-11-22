// SPDX-License-Identifier: MIT OR Apache-2.0
//! Code enters a crate only from files that the stage reads, and the two
//! names that the stage follows keep their names: what breaks either is
//! the stage's own finding, `[source]`, at its line.
//!
//! **Where code enters.** The stage reads the Rust files that its walk of a
//! crate reads ([`crate::stages::source::walk::reads`]), and no other file,
//! so every lint of the stage would pass over code that the compiler reads
//! from elsewhere. Two things of Rust bring code from a file by its name: a
//! `path` attribute, which says which file a `mod` is read from
//! ([`crate::syntax::rust::PATHED`]), and the macro `include!`, by whatever
//! path it is named, where it stands as a call and among the tokens that
//! another macro is given or defines ([`crate::syntax::rust::INCLUDE`]).
//! Each is held to a file that the walk reads: it is named by one plain
//! string literal, and the name leads to a file that ends in `.rs`, inside
//! the folder of the crate that holds the file which names it, and outside
//! cargo's own target directory at that crate's root. A finding is anything
//! else: a file of another ending, a file outside the crate or under its
//! target directory, a raw string, an `include!` whose argument a macro
//! builds, as generated code is included, and a `path` that names a folder
//! for the `mod`s inside a `mod` with a body.
//!
//! No crate has an exception today. A crate that must include generated
//! code is given its exception in the change that brings it.
//!
//! `include_str!` and `include_bytes!` bring data, and are not judged.
//!
//! **What the build reads.** Cargo builds a target, or a build script, from
//! the file that the manifest names, wherever it lies. One whose source
//! lies outside its crate's folder is code that enters the crate from a
//! file that the walk does not read, and is a finding at the manifest
//! ([`built`]).
//!
//! **The names that are followed.** The stage knows `include!` and the
//! attribute `test` by their names, and the reader of what a crate reads
//! knows its macros by theirs ([`crate::syntax::rust::FOLLOWED`]); neither
//! follows another name. So a `use` that gives one of them another name
//! ([`crate::syntax::rust::RENAMED`]) is a finding where it stands: under
//! that name a call would bring code that no lint reads, a test would be
//! judged by no lint of tests, and a file that a crate reads would be no
//! file of the crate. A `use` of a path of the crate's own is none.
//!
//! **A doc test brings in no code.** rustdoc compiles a doc test as a
//! crate of its own, and what it reads from another file no lint reads. So
//! in a block that rustdoc compiles, a call of `include!`, an attribute
//! that names `path` with a value, and a `use` that gives the standard
//! `include` another name are each a finding at their line
//! ([`crate::stages::source::doctest::brought`]), whatever file they name:
//! the code is written in the example. They are found as text, so a
//! comment or a string of the example that spells one is a finding too.
//!
//! **What a reader of syntax does not see,** and this judgment therefore
//! does not hold: a `mod` line or an `include!` that the expansion of a
//! macro writes; and a name given to `core` or `std` themselves, by
//! `extern crate` or by `use`, under which a second `use` renames one of
//! the two.

use crate::affected::reads::outside;
use crate::context::Context;
use crate::finding::Finding;
use crate::stages::source::doctest::{self, Brought};
use crate::stages::source::walk::{self, Target};
use crate::syntax::copy::slice;
use crate::syntax::found::Match;
use crate::system::System;

/// The stage's own finding, under its own name: what this judgment and
/// `followed` report.
pub const OWN: &str = "source";

/// Returns a finding for each `path` attribute and each `include!` of the
/// file at `path` that brings code from a file the stage does not read,
/// for each `use` that gives `include` or `test` another name, and for
/// each place where a doc test brings code in, from the matches of the
/// file and its text, in the order of the lines. `own`
/// is the folder of the crate that holds the file, from the root, and
/// empty for a crate at the root; `target` says whether cargo's own target
/// directory stands at that crate's root.
#[must_use]
pub fn findings(
    path: &str,
    own: &str,
    target: Target,
    matches: &[Match],
    source: &str,
) -> Vec<Finding> {
    let mut findings: Vec<Finding> = matches
        .iter()
        .filter_map(|found| {
            let text = slice(source, found.start, found.end);
            let (what, named) = if found.is("include") {
                // What the macro is given, as the rule gives it: among the
                // tokens of another macro the match is the name alone.
                let given = found
                    .value
                    .map_or("", |(start, end)| slice(source, start, end));
                ("`include!`", included(given))
            } else if found.is("pathed") {
                ("`path` attribute", pathed(text))
            } else if found.is("renamed") {
                return Some(renamed(path, found.line, text));
            } else {
                return None;
            };
            let from = match named {
                Some(name) if read(path, own, target, name) => return None,
                Some(name) => format!("`{name}`"),
                None => "what is no one plain string literal".to_owned(),
            };
            Some(Finding::new(
                OWN,
                path,
                found.line,
                &format!(
                    "The {what} brings code into the crate from {from}, and the stage reads no such file: code enters a crate only from a file that ends in `.rs` inside the crate's folder and outside cargo's own target directory."
                ),
                "Put the code in a file that ends in `.rs` inside the crate's folder, and declare it with a `mod` line. A crate that must include generated code is given its exception in the change that brings it.",
            ))
        })
        .collect();
    findings.extend(
        doctest::brought(matches, source)
            .into_iter()
            .map(|(line, what)| in_a_doc_test(path, line, what)),
    );
    findings.sort_by_key(|finding| finding.line);
    findings
}

/// The finding for what brings code into a doc test, at `line`.
fn in_a_doc_test(path: &str, line: u32, what: Brought) -> Finding {
    let message = match what {
        Brought::Include => {
            "The `include!` brings code into this doc test from another file, and the stage reads no such file: a doc test brings in no code."
        }
        Brought::Path => {
            "The `path` attribute brings code into this doc test from another file, and the stage reads no such file: a doc test brings in no code."
        }
        Brought::Renamed => {
            "The `use` gives the macro `include` another name in this doc test, and the stage follows the macro by its own name alone: a doc test brings in no code."
        }
    };
    Finding::new(OWN, path, line, message, "Write the code in the example.")
}

/// The finding for a `use` that gives another name to `include`, to `test`
/// or to a macro that the reader of what a crate reads follows by its own
/// name: `clause` is its part `<path> as <name>`.
fn renamed(path: &str, line: u32, clause: &str) -> Finding {
    let given: String = clause
        .split_whitespace()
        .take_while(|word| *word != "as")
        .collect();
    let named = given.rsplit("::").next().unwrap_or(&given);
    let named = named.strip_prefix("r#").unwrap_or(named);
    let (message, fix) = match named {
        "include" => (
            "The `use` gives the macro `include` another name, and the stage follows the macro by its own name alone: a call by the other name would bring code into the crate that no lint reads.".to_owned(),
            "Call `include!` by its own name, and remove the `as`.".to_owned(),
        ),
        "test" => (
            "The `use` gives the attribute `test` another name, and the stage follows the attribute by its own name alone: a test under the other name would be judged by no lint of tests.".to_owned(),
            "Write `#[test]` by its own name, and remove the `as`.".to_owned(),
        ),
        read => (
            format!(
                "The `use` gives the macro `{read}` another name, and the reader of what a crate reads follows the macro by its own name alone: under the other name a file that the crate reads would be taken for no file of the crate, and a change to it would run no test of the crate."
            ),
            format!("Call `{read}!` by its own name, and remove the `as`."),
        ),
    };
    Finding::new(OWN, path, line, &message, &fix)
}

/// Returns a finding for each target and each build script of the crates
/// in the folders `crates`, each from the root, whose source lies outside
/// its crate's folder: at the manifest, at the line that names the source
/// when one does, else at its first line.
#[must_use]
pub fn built(context: &Context, system: &dyn System, crates: &[String]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for package in &context.packages {
        let own = package.manifest.trim_end_matches("Cargo.toml");
        if !crates
            .iter()
            .any(|folder| folder == own.trim_end_matches('/'))
        {
            continue;
        }
        let manifest = system.read(&context.root.join(&package.manifest));
        for built in outside(package) {
            let file = built.source.rsplit('/').next().unwrap_or(&built.source);
            let line = manifest.as_deref().ok().and_then(|text| {
                text.lines().position(|line| {
                    let key = line.trim_start();
                    (key.starts_with("path") || key.starts_with("build")) && line.contains(file)
                })
            });
            let what = if built.kind == "custom-build" {
                "build script".to_owned()
            } else {
                format!("target `{}`", built.name)
            };
            findings.push(Finding::new(
                OWN,
                &package.manifest,
                line.and_then(|at| u32::try_from(at + 1).ok()).unwrap_or(1),
                &format!(
                    "The {what} brings code into the crate from `{}`, and the stage reads no such file: code enters a crate only from a file that ends in `.rs` inside the crate's folder and outside cargo's own target directory.",
                    built.source
                ),
                "Put the source in a file that ends in `.rs` inside the crate's folder, and name that file in the manifest.",
            ));
        }
    }
    findings
}

/// The file that a call of `include!` names, when what it is given,
/// `given` with its brackets, is one plain string literal, with or without
/// a comma after it.
fn included(given: &str) -> Option<&str> {
    let given = given.trim();
    let inner = [('(', ')'), ('[', ']'), ('{', '}')]
        .iter()
        .find_map(|(open, close)| given.strip_prefix(*open)?.strip_suffix(*close))?
        .trim();
    let inner = inner.strip_suffix(',').unwrap_or(inner).trim_end();
    let name = inner.strip_prefix('"')?.strip_suffix('"')?;
    (!name.contains(['"', '\\'])).then_some(name)
}

/// The file that the attribute `attribute` names after `path =`, when that
/// is one plain string literal.
fn pathed(attribute: &str) -> Option<&str> {
    attribute.match_indices("path").find_map(|(at, word)| {
        let after = attribute.get(at + word.len()..)?.trim_start();
        let value = after.strip_prefix('=')?.trim_start();
        let (name, _) = value.strip_prefix('"')?.split_once('"')?;
        (!name.contains('\\')).then_some(name)
    })
}

/// Whether the stage reads the file that the file at `path` names as
/// `named`: from the folder of `path` the name leads to a place inside
/// `own`, and the walk of that crate reads the file there.
fn read(path: &str, own: &str, target: Target, named: &str) -> bool {
    if named.starts_with('/') {
        return false;
    }
    let mut at: Vec<&str> = path.split('/').collect();
    at.pop();
    for part in named.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if at.pop().is_none() {
                    return false;
                }
            }
            name => at.push(name),
        }
    }
    let led = at.join("/");
    let rest = if own.is_empty() {
        Some(led.as_str())
    } else {
        led.strip_prefix(own)
            .and_then(|rest| rest.strip_prefix('/'))
    };
    rest.is_some_and(|rest| walk::reads(rest, target))
}
