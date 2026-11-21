// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask semantic`, end to end, over a fake machine with a far side
//! ([`far`]): no program starts, and no model is asked.
//!
//! - `exits.rs`: each exit, and what the mode does to a finding; under
//!   `exits/`, what the far side's silence may become;
//! - `own.rs`: the command's own findings, under either mode;
//! - `rule_files.rs`: where rules stand, and a rule file that is not YAML;
//! - `change.rs`: what a change is asked, and what each answer becomes;
//!   under `change/`, what it inherits, where a dismissal stands, a file
//!   that cannot be asked, and a change that edits the rules;
//! - `view.rs`: what perch is shown, and where;
//! - `kept.rs`: which answers a second run finds;
//! - `calibrate.rs`: the labelled cases, and a rule that has none; under
//!   `calibrate/`, a case that was not measured;
//! - `pinned.rs`: perch's pin and its lock, as `doctor` holds them;
//! - `install.rs`: the install of perch from its lock, and its failures;
//! - `recorded.rs`: real runs, replayed from `cases/semantic/`;
//! - `standing.rs`: a rule against the tree, with no far side;
//! - `stale.rs`: a labelled case that names what is not there;
//! - `stage.rs`: the stage `semantic-files` of `verify`.

mod calibrate;
mod change;
mod exits;
mod far;
mod install;
mod kept;
mod own;
mod pinned;
mod recorded;
mod rule_files;
mod stage;
mod stale;
mod standing;
mod view;
