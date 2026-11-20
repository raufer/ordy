// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask semantic`, end to end, over a fake machine with a far side
//! ([`far`]): no program starts, and no model is asked.
//!
//! - `exits.rs`: each exit, and what the mode does to a finding;
//! - `own.rs`: the command's own findings, under either mode;
//! - `change.rs`: what a change is asked, and what each answer becomes;
//! - `view.rs`: what perch is shown, and where;
//! - `kept.rs`: which answers a second run finds;
//! - `calibrate.rs`: the labelled cases, and a rule that has none;
//! - `pinned.rs`: perch's pin and its lock, as `doctor` holds them;
//! - `install.rs`: the install of perch from its lock, and its failures;
//! - `recorded.rs`: real runs, replayed from `cases/semantic/`.

mod calibrate;
mod change;
mod exits;
mod far;
mod install;
mod kept;
mod own;
mod pinned;
mod recorded;
mod view;
