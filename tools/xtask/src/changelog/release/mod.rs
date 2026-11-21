// SPDX-License-Identifier: MIT OR Apache-2.0
//! Prepares a release from the waiting files, and holds `CHANGELOG.md` to the releases' entries.
//!
//! `cargo xtask release` is a maintainer's command, and it writes, as `gen`
//! does; `verify` rewrites nothing. It works out the release's version
//! ([`version`]), gathers the files that wait under `changes/` into that
//! version's entry under `releases/` ([`entry`]) and removes them, writes
//! `CHANGELOG.md` from every entry ([`page`]), raises the program's version
//! where its manifest states it ([`program`]), and prints the entry as one
//! line of JSON, which a release attaches ([`command`]).
//!
//! The day of a release is an argument of the command ([`day`]): nothing
//! here reads a clock.
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `CHANGE-003` | each entry under `releases/` has its form, and `CHANGELOG.md` is what the entries give: with no entry there is no such file | [`held`] |
//!
//! The stage `changelog` gives the findings of `CHANGE-003`, so a release
//! that was altered after it was made is found like any other change.

pub mod command;
pub mod day;
pub mod entry;
pub mod held;
pub mod page;
pub mod program;
pub mod version;

/// The folder that holds the gathered entries, one file for each version,
/// from the root.
pub const FOLDER: &str = "releases";

/// The page that the entries give, from the root.
pub const PAGE: &str = "CHANGELOG.md";
