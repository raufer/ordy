// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints that keep what a guide says true: `GUIDE-005`, `GUIDE-007` and `GUIDE-011`.
//!
//! A guide says what holds now, and so its prose holds no date, no to-do
//! mark and no promise ([`prose`]). A guide prescribes what an agent may
//! run, and so no command that the guard refuses, a run of a whole tier
//! first among them ([`tiers`]). And a hub describes its
//! part, so a change that removes or moves a file under it brings the hub,
//! or says why not ([`moved`]). The first two read every guide, a hub and
//! each guide of [`crate::stages::guides::roster`]; the third reads the
//! change against its base, and the hubs.

pub mod moved;
pub mod prose;
pub mod tiers;
