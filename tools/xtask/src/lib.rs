// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges a change to the repository with `cargo xtask verify`, writes every generated file with `cargo xtask gen`, and checks the pinned tools with `cargo xtask doctor`.
//!
//! The contract of every command:
//!
//! | Exit | Meaning |
//! |---|---|
//! | `0` | clean |
//! | `1` | findings on standard output, one a line: `[LINT-ID] path:line: what — fix: how` |
//! | `2` | a tool itself failed, and nothing was found; one line for each tool on standard error |
//!
//! A finding outranks a tool's failure: a run with both exits `1`, and prints
//! both. Notes go to standard error and move no exit code. The stages only
//! decide; [`run`] alone prints and exits.
//!
//! `verify` runs what the change affects and no more: the changed set comes
//! from [`changed`], what it affects in the workspace from [`affected`], and
//! each stage says whether it runs, with a note that says why when it does not.
//! The crates that depend on a changed one are CI's, and no stage compiles
//! them on the laptop. `verify --all` runs every stage over the whole
//! workspace, and keeps the change read against the base for the stages that
//! judge a change so, which read it through
//! [`Context::against`](crate::context::Context::against).
//!
//! A stage is a [`stage::Stage`]. The stages that `verify` runs are the list
//! that [`stages::standard`] returns, and a later lint is one more item there.
//! The generated files, their generators and `gen` are under `src/gen/`.
//! `cargo xtask hook` answers the hooks of a coding harness, by the same
//! exits and with a reply in the harness's own form: [`hook`].
//! What the workflow asks of the tool, the plan of a run, the tests that the
//! runner lists at the base and in the change, and the verdict of its one
//! required job, is [`ci`]. Every lint has a row of the one table, [`lints`],
//! which `cargo xtask explain` prints.
//!
//! `cargo xtask semantic` is no stage of `verify`: it asks a model, and its
//! contract, which adds exit `3` for a far side that does not answer, is
//! [`semantic`]'s.
//!
//! `cargo xtask release`, a maintainer's command, prepares a release:
//! [`changelog::release`].
//!
//! `cargo xtask land [--check] NUMBER` judges a pull request and lands it on
//! `main`, squashed at the head it judged, by the same exits: [`land`].

pub mod affected;
pub mod args;
pub mod base;
pub mod changed;
pub mod changelog;
pub mod ci;
mod command;
pub mod context;
pub mod doctor;
pub mod finding;
pub mod r#gen;
pub mod hook;
pub mod junit;
pub mod known;
pub mod land;
pub mod lints;
pub mod map;
pub mod render;
pub mod rewrite;
pub mod rules;
pub mod semantic;
pub mod stage;
pub mod stages;
pub mod syntax;
pub mod system;
pub mod upstream;

pub use command::{run, verify};
