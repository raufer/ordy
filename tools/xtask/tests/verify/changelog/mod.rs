// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `changelog` over the fake machine: `CHANGE-001`, `CHANGE-002`
//! and the census of the table of surfaces, each judgment with a case that
//! must fail, and a control that passes. Each case under `cases/changelog/`
//! was recorded on a scratch git repository that is a copy of this tree,
//! less the row of the Python package, whose folder a stand-in does not
//! hold: a change to its working tree or its index, run through `verify
//! --fast` against `main`. A case holds what the run printed, what git answered it,
//! the files that the stage read and the JSON files that it listed, in the
//! form that `crate::upstream::recorded` reads; the fake machine answers
//! with them, and the run here must print what the real one printed.
//!
//! What no recorded run reaches is on the fake machine alone: in `stage.rs`,
//! how the stage stands to git and to its base; in `folder.rs`, what it
//! does with a table that does not read and with what lies under
//! `changes/` or in a surface's folder; in `removal.rs`, a machine built
//! by hand whose change takes a row out of the table. `table.rs` holds the committed table of surfaces
//! and `docs/versioning.md` to each other. `release/` holds the command
//! that prepares a release, and `CHANGE-003`.

mod case;
mod folder;
mod recorded;
mod release;
mod removal;
mod stage;
mod table;

pub(crate) use case::replayed;
