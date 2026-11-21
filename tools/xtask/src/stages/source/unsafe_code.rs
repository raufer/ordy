// SPDX-License-Identifier: MIT OR Apache-2.0
//! `unsafe` appears nowhere (`UNSAFE-001`): a place where a Rust file of a
//! crate or a tool spells the word, and an attribute that lowers the lint by
//! which the workspace refuses it, are each a finding at their line.
//!
//! The workspace denies the compiler's lint `unsafe_code`. This lint holds
//! what that setting cannot: the word in a file that no build compiles, and
//! the attribute that would lift the denial for an item, a module or a
//! crate. What counts:
//!
//! - the word itself ([`crate::syntax::rust::UNSAFE`]): a block, an `extern`
//!   block with or without the word, and the keyword as a part of a
//!   function or a function's type, an `impl`, a trait, an attribute, or
//!   the tokens that a macro is given or defines;
//! - the word in a doc test ([`crate::stages::source::doctest`]): rustdoc
//!   compiles and runs the code blocks of a doc, each as a crate of its
//!   own, which the workspace's denial does not reach;
//! - an attribute that lowers `unsafe_code`
//!   ([`crate::syntax::rust::LIFTED`]): `allow`, `expect` or `warn` of it,
//!   inner or outer, alone or among other lints, and through a `cfg_attr`
//!   to any depth, whose condition is not weighed.
//!
//! A name may be written raw, as `r#allow` and `r#unsafe_code` are: the
//! compiler takes it for the same name, and so does this lint.
//!
//! No crate has an exception today. A crate that must hold the word is given
//! its exception in the change that brings the crate, stated where
//! `crates/map.toml` states what a crate is held to.
//!
//! **What a reader of syntax does not see,** and this lint therefore does
//! not hold: an `unsafe` that a macro of another crate writes into what it
//! expands to. No file of the tree spells it, so no reader of source finds
//! it; the compiler's own lint judges an expansion as it judges any code,
//! and what a dependency's macro is trusted with is a review's to hold.
//! Code that the compiler reads from a file the stage does not is refused
//! where it enters the crate ([`crate::stages::source::entry`]).
//!
//! A finding of this lint is mended and never listed in `known.toml`.

use crate::finding::Finding;
use crate::stages::source::doctest;
use crate::syntax::found::Match;

/// The id of a place where `unsafe` appears, or its refusal is lifted.
pub const LINT: &str = "UNSAFE-001";

/// What to do about the word.
const WITHOUT: &str = "Write it without `unsafe`. A crate that must hold the word is given its exception in the change that brings the crate.";

/// Returns a finding for each place of the file at `path` that spells
/// `unsafe`, in its code or in a doc test, and for each attribute that
/// lowers `unsafe_code`, from the matches of the file and its text, in the
/// order of the lines.
#[must_use]
pub fn findings(path: &str, matches: &[Match], source: &str) -> Vec<Finding> {
    let mut findings: Vec<Finding> = matches
        .iter()
        .filter_map(|found| {
            let (message, fix) = if found.is("unsafe") {
                (
                    "The file spells `unsafe` here, and no file of a crate or a tool of this workspace may.",
                    WITHOUT,
                )
            } else if found.is("lifted") {
                (
                    "The attribute lowers `unsafe_code`, the compiler's lint by which the workspace refuses `unsafe`.",
                    "Remove the attribute, and what it would have let through.",
                )
            } else {
                return None;
            };
            Some(Finding::new(LINT, path, found.line, message, fix))
        })
        .collect();
    findings.extend(doctest::lines(matches, source).into_iter().map(|line| {
        Finding::new(
            LINT,
            path,
            line,
            "A doc test spells `unsafe` here: rustdoc compiles and runs this block, and the workspace's denial of `unsafe_code` does not reach it.",
            "Write the example without `unsafe`, or state a language such as `text` when the block is no code to run.",
        )
    }));
    findings.sort_by_key(|finding| finding.line);
    findings
}
