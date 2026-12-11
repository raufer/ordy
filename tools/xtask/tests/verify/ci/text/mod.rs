// SPDX-License-Identifier: MIT OR Apache-2.0
//! The text of every committed workflow, checked before it is parsed: the
//! one reading that every holder of a workflow takes its document from,
//! which refuses a character that two readers of YAML may read apart, and
//! an anchor or an alias, which two readers may resolve apart (`read.rs`);
//! and each of these, planted in each workflow, refused by each of its
//! holders (`planted.rs`).

mod planted;
mod read;

pub(crate) use read::read;
