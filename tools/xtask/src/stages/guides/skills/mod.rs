// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints on the guides that are no hub: `GUIDE-004`, and what an agent always reads.
//!
//! A guide that is no hub is a skill's index or reference, a pattern or a
//! rule card; which file is which is [`crate::stages::guides::roster`]'s.
//! [`front`] reads a skill's front matter, [`form`] is `GUIDE-004`: the
//! front matter, the sizes of each kind, no raw HTML in any, and the
//! references that an index links; [`reserved`] is its part on a skill's
//! and a command file's name, which is none that a harness keeps for
//! itself. [`loaded`] is the part of `GUIDE-002` that holds the always-loaded
//! set: the rule cards together, and the skills' descriptions together.

pub mod form;
pub mod front;
pub mod loaded;
pub mod reserved;
