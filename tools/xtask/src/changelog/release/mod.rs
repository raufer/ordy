// SPDX-License-Identifier: MIT OR Apache-2.0
//! Prepares a release from the waiting files, and holds `CHANGELOG.md` to the releases' entries.
//!
//! `cargo xtask release` is a maintainer's command, and it writes, as `gen`
//! does; `verify` rewrites nothing. On a tree that is as its commit holds
//! it, it works out the release's version ([`version`]), gathers the files
//! that wait under `changes/` into that version's entry under `releases/`
//! ([`entry`]) and removes them, writes `CHANGELOG.md` from every entry
//! ([`page`]), raises each number where the tree states one ([`numbers`],
//! [`program`]), brings the lock files in line ([`steps`]), and prints the
//! entry as one line of JSON, which a release attaches ([`command`]).
//!
//! The day of a release is an argument of the command ([`day`]): nothing
//! here reads a clock.
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `CHANGE-003` | each entry under `releases/` has its form, a patch's holds no change that breaks, and what the entries give is what the tree holds: `CHANGELOG.md`, and the program's version | [`held`] |
//! | `CHANGE-004` | a released entry is history: a change alters and removes none, and adds one at most, above every other | [`history`] |
//!
//! The entry that a change adds is held to more than its form: each change
//! of it as `CHANGE-001` holds a waiting file ([`added`]).
//!
//! The stage `changelog` gives the findings of both lints, so a release
//! that was altered after it was made is found like any other change.
//! `CHANGELOG.md` is a generated file: `cargo xtask gen` writes it by the
//! writer that the command uses.

pub mod added;
pub mod command;
pub mod day;
pub mod entry;
pub mod held;
pub mod history;
pub mod numbers;
pub mod page;
pub mod program;
pub mod steps;
pub mod version;

/// The folder that holds the gathered entries, one file for each version,
/// from the root.
pub const FOLDER: &str = "releases";

/// The page that the entries give, from the root.
pub const PAGE: &str = "CHANGELOG.md";
