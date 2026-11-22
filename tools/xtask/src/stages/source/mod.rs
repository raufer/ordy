// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the lints that read the syntax of the tree's own source: a test's oracle and its scenario, the word `unsafe`, and a suppression's form.
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `TEST-017` | a test function holds an oracle | [`oracle`] |
//! | `TEST-005` | a test's doc holds its three parts, in their order | [`scenario`] |
//! | `UNSAFE-001` | `unsafe` appears nowhere, and nothing lowers its refusal | [`unsafe_code`] |
//! | `LINTS-002` | a suppression names its lint and its reason, in place, in one form | [`suppression`] |
//! | `STRUCT-005` | a crate's root, a `lib.rs`, a `mod.rs` or a library's own source, holds doc text, `mod` lines and re-exports alone | [`root`] |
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
pub mod root;
pub mod scenario;
mod stage;
pub mod suppression;
pub mod unsafe_code;
pub mod walk;

#[cfg(test)]
mod tests;

pub use stage::{FOLDER, RULES, Source, rules};
