// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `changelog` over the fake machine: `CHANGE-001` and
//! `CHANGE-002`, each with a case that must fail, and a control that
//! passes. Each case under `cases/changelog/` was recorded on a scratch git
//! repository that is a copy of this tree: a change to its working tree,
//! run through `verify --fast` against `main`. A case holds what the run
//! printed, what git answered it, and the files that the stage read, in the
//! form that `crate::upstream::recorded` reads; the fake machine answers
//! with them, and the run here must print what the real one printed.
//!
//! What no recorded run reaches is on the fake machine alone, in
//! `stage.rs`. `table.rs` holds the committed table of surfaces and
//! `docs/versioning.md` to each other.

mod recorded;
mod stage;
mod table;
