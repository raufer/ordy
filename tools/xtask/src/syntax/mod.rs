// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the syntax of Rust and Python texts with ast-grep, for every part that judges source.
//!
//! This part is the tree's one reader of syntax, and ast-grep never reads a
//! file of the tree. A part hands over texts, and
//! ast-grep reads a copy of each, kept under cargo's target directory
//! ([`copy`]), under a configuration that the tool writes itself, with the
//! copies after `--` and in batches ([`scan`]). So nothing that a change
//! puts in the tree changes what is read: no comment that tells ast-grep to
//! disregard a line, no configuration of the project's, no name that reads
//! as an option, and no number of files.
//!
//! Every text given owes an answer: a rule of each language matches the root
//! of a file with text, whether or not the file parses ([`rust::FILE`],
//! [`python::FILE`]). A text with no answer was passed over, and that is a
//! failed tool for that text, never "nothing found".
//!
//! A rule's text has one home, [`rust`] or [`python`]; a part names the
//! rules it needs and reads the matches ([`found`]). What a match means for
//! a lint is that lint's to say, beside its judgment; which functions are
//! tests is said once, for every lint of tests ([`mod@test`]).

pub mod copy;
pub mod found;
pub mod python;
pub mod rust;
pub mod scan;
pub mod test;

/// Returns `rules` as the one text that ast-grep takes: each rule after a
/// line of three dashes, in the order given.
#[must_use]
pub fn set(rules: &[&str]) -> String {
    rules.join("---\n")
}
