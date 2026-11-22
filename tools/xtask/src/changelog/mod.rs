// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the changelog as data: the files of `changes/`, the table of surfaces and what a change owes.
//!
//! `docs/versioning.md` states the policy: a pull request that changes what
//! a surface's file states adds one small file under `changes/`, which a
//! release gathers into its version of the changelog. This part holds each
//! file to its form, the table of surfaces to the tree, and a change to what
//! it owes for the surfaces that it touches:
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `CHANGE-001` | a change's file has its form | [`form`] |
//! | `CHANGE-002` | a change brings the file that it owes: for a surface's file altered or removed, for a row's `files` altered, for a row added, for a row removed; and it removes no file of `changes/`, but with the row of a surface that no release held | [`owed`] |
//! | `CHANGE-003` | each release entry has its form, and `CHANGELOG.md` is what the release entries give | [`release::held`] |
//! | `[surfaces]` | the table of surfaces reads, and accounts for the folders that it names: no file of a stable surface's kind lies in one unnamed, no row names what the tree lacks, and no part of a surface's path is a link | [`surfaces`], [`census`] |
//!
//! The table of surfaces, `surfaces.toml` in this crate's folder, is the
//! versioning page's table as data: each surface's name, its tier and the committed
//! files that state it ([`surfaces`]). One stage, `changelog`
//! ([`stage::Changelog`]), reads the table, the tree and the files and
//! gives the findings; [`base`] reads from git what the base of a change
//! held, [`nearest`] finds the word that a mistyped one meant, and [`text`]
//! cuts a change's text as Markdown reads it.
//! [`release`] holds the command that prepares a release, `cargo xtask
//! release`, which gathers the waiting files and writes `CHANGELOG.md`.
//!
//! What is held is what a committed file states. A behaviour that no file
//! of a surface states is not held here: the tests and a review hold it.
//! That every command of the tree has a row is held by a test of this
//! crate, which reads the commands from the tree's committed description.

pub mod base;
pub mod census;
pub mod form;
pub mod nearest;
pub mod owed;
pub mod release;
pub mod stage;
pub mod surfaces;
pub mod text;
