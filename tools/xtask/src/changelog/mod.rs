// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the changelog as data: each file of `changes/` to its form, the table of surfaces to the tree, and a change to what it owes for the surfaces that it touches.
//!
//! `docs/versioning.md` states the policy: a pull request that changes what
//! a surface's file states adds one small file under `changes/`, which a
//! release gathers into its version of the changelog. This part holds what
//! a change brings:
//!
//! | Id | What it holds | Where |
//! |---|---|---|
//! | `CHANGE-001` | a change's file has its form | [`form`] |
//! | `CHANGE-002` | a change brings the file that it owes: for a surface's file altered or removed, for a row added, for a row removed; and it removes no file of `changes/` | [`owed`] |
//! | `surfaces` | the table of surfaces reads, and accounts for the tree: no file of a surface's kind lies outside it, and no row names what the tree lacks | [`surfaces`], [`census`] |
//!
//! The table of surfaces, `surfaces.toml` in this crate's folder, is the
//! page's table as data: each surface's name, its tier and the committed
//! files that state it ([`surfaces`]). One stage, `changelog`
//! ([`stage::Changelog`]), reads the table, the tree and the files and
//! gives the findings; [`base`] reads from git what the base of a change
//! held, and [`nearest`] finds the word that a mistyped one meant.
//!
//! What is held is what a committed file states. A behaviour that no file
//! of a surface states is not held here: the tests and a review hold it.

pub mod base;
pub mod census;
pub mod form;
pub mod nearest;
pub mod owed;
pub mod stage;
pub mod surfaces;
