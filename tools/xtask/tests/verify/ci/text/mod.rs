// SPDX-License-Identifier: MIT OR Apache-2.0
//! The text of every committed workflow, checked before it is parsed: the
//! one reading that every holder of a workflow takes its document from,
//! which refuses a character that two readers of YAML may read apart
//! (`read.rs`); and that character, planted in each workflow where it
//! changes nothing that this reading sees, refused by each of its holders
//! (`planted.rs`).

mod planted;
mod read;

pub(crate) use read::read;
