// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints on the hubs, each judgment with a stand-in workspace that must
//! fail, beside one that must pass (`recorded.rs`). Each case under
//! `cases/guides/` holds what cargo printed in that workspace, what
//! `verify --fast` printed there, its manifests, its hubs as `cargo xtask
//! gen` wrote them with the one plant, and each crate's source cut to its
//! first doc line; `grown.txt` holds what git printed too, and `control.txt`
//! two sources of the tool, cut to the lines that its hub names. What the
//! stage does around its judgments is in `stage.rs`, and what it reads of
//! the tree in `tree.rs`.

mod recorded;
mod stage;
mod tree;
