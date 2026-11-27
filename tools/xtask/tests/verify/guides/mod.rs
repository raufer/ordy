// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints on the hubs, each judgment with a stand-in workspace that must
//! fail, beside one that must pass (`recorded.rs`; what a hub's Markdown is
//! read as in `markdown.rs`, and where a hub stands in `places.rs`; the
//! link that a harness reads the skills through, as the tree holds it, in
//! `harness.rs`). Each
//! case under `cases/guides/` holds what cargo printed in that workspace,
//! what `verify --fast` printed there, its manifests, its hubs as `cargo
//! xtask gen` wrote them with the one plant, and each crate's source cut to
//! its first doc line; `grown.txt` holds what git printed too,
//! `symlink.txt` names the file that is a symbolic link, and `control.txt`
//! holds one source of the tool, cut to the line that its hub names. What
//! the stage does around its judgments is in `stage.rs`, and what it reads
//! of the tree in `tree.rs`. The lints on every guide, a skill, a pattern and
//! a rule card beside the hubs, have their cases in `every.rs`, whose
//! stand-in holds those guides too; and the lint on a moved file, in
//! `moved.rs`, has two, each a branch of a scratch repository with what git
//! printed in it. That a file which git ignores answers no claim of a guide
//! is in `held.rs`, and what a guide names as holding a rule in `holding.rs`,
//! whose case holds a crate's file of tests whole, beside `holders.txt`, the
//! census of the repository's own lines that name a holder, with the names
//! that the tool read on each.

mod case;
mod every;
mod harness;
mod held;
mod holding;
mod markdown;
mod moved;
mod places;
mod recorded;
mod stage;
mod tree;
