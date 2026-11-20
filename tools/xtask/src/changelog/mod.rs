// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the changelog as data: every file of `changes/` to its form, and a change that moves a surface's pin to a file that names the surface.
//!
//! `docs/versioning.md` states the policy: a pull request that changes a
//! surface adds one small file under `changes/`, which a release gathers
//! into that version's entry. This part holds what a change brings:
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `CHANGE-001` | a change's file has its form | [`form`] |
//! | `CHANGE-002` | a change that moves a surface's pin brings a file that names the surface | [`owed`] |
//! | `surfaces` | the table of surfaces reads, row by row | [`surfaces`] |
//!
//! The table of surfaces, `surfaces.toml` in this crate's folder, is the
//! page's table as data: each surface's name, its tier and the committed
//! files that pin it ([`surfaces`]). One stage, `changelog`
//! ([`stage::Changelog`]), reads the table and the files and gives the
//! findings; [`nearest`] finds the word that a mistyped one meant.

pub mod form;
pub mod nearest;
pub mod owed;
pub mod stage;
pub mod surfaces;
