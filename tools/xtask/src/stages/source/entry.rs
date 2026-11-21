// SPDX-License-Identifier: MIT OR Apache-2.0
//! Code enters a crate only from files that end in `.rs` inside the crate's
//! folder: a `path` attribute or an `include!` that brings code from
//! anywhere else is the stage's own finding, `[source]`, at its line.
//!
//! The stage reads every Rust file of a crate's folder, and no other file,
//! so every lint of the stage would pass over code that the compiler reads
//! from elsewhere. Two things of Rust bring code from a file by its name: a
//! `path` attribute, which says which file a `mod` is read from
//! ([`crate::syntax::rust::PATHED`]), and the macro `include!`
//! ([`crate::syntax::rust::INCLUDE`]). Each is held to a file that the stage
//! reads: it is named by one plain string literal, its name ends in `.rs`,
//! and the name leads to a place inside the folder of the crate that holds
//! the file which names it. A finding is anything else: a file of another
//! ending, a file outside the crate, a raw string, and an `include!` whose
//! argument a macro builds, as generated code is included.
//!
//! No crate has an exception today. A crate that must include generated
//! code is given its exception in the change that brings it.
//!
//! `include_str!` and `include_bytes!` bring data, and are not judged.
//!
//! **What a reader of syntax does not see,** and this judgment therefore
//! does not hold: a `mod` line or an `include!` that a macro writes.

use std::path::Path;

use crate::finding::Finding;
use crate::syntax::copy::slice;
use crate::syntax::found::Match;

/// What a finding of this judgment is reported as: the stage's own name.
const STAGE: &str = "source";

/// Returns a finding for each `path` attribute and each `include!` of the
/// file at `path` that brings code from a file the stage does not read,
/// from the matches of the file and its text. `own` is the folder of the
/// crate that holds the file, from the root, and empty for a crate at the
/// root.
#[must_use]
pub fn findings(path: &str, own: &str, matches: &[Match], source: &str) -> Vec<Finding> {
    let mut findings: Vec<Finding> = matches
        .iter()
        .filter_map(|found| {
            let text = slice(source, found.start, found.end);
            let (what, named) = if found.is("include") {
                ("`include!`", included(text))
            } else if found.is("pathed") {
                ("`path` attribute", pathed(text))
            } else {
                return None;
            };
            let from = match named {
                Some(name) if read(path, own, name) => return None,
                Some(name) => format!("`{name}`"),
                None => "what is no one plain string literal".to_owned(),
            };
            Some(Finding::new(
                STAGE,
                path,
                found.line,
                &format!(
                    "The {what} brings code into the crate from {from}, and the stage reads no such file: code enters a crate only from files that end in `.rs` inside the crate's folder."
                ),
                "Put the code in a file that ends in `.rs` inside the crate's folder, and declare it with a `mod` line. A crate that must include generated code is given its exception in the change that brings it.",
            ))
        })
        .collect();
    findings.sort_by_key(|finding| finding.line);
    findings
}

/// The file that the call `call` of `include!` names, when its argument is
/// one plain string literal.
fn included(call: &str) -> Option<&str> {
    let (_, given) = call.split_once('!')?;
    let given = given.trim();
    let inner = [('(', ')'), ('[', ']'), ('{', '}')]
        .iter()
        .find_map(|(open, close)| given.strip_prefix(*open)?.strip_suffix(*close))?;
    let name = inner.trim().strip_prefix('"')?.strip_suffix('"')?;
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
/// `named`: its name ends in `.rs`, and from the folder of `path` it leads
/// to a place inside `own`.
fn read(path: &str, own: &str, named: &str) -> bool {
    let rust = Path::new(named)
        .extension()
        .is_some_and(|ending| ending == "rs");
    if !rust || named.starts_with('/') {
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
    own.is_empty() || at.join("/").starts_with(&format!("{own}/"))
}
