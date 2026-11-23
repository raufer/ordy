// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's statements read into facts: `statements.rs` goes through them,
//! with the bodies and the guards that each stands in; `within.rs` names a
//! body and a guard; `imports.rs`, `definitions.rs` and `names.rs` read what
//! a statement imports, defines and lists; and `uses.rs` finds where a name
//! is used while its module loads.

mod definitions;
mod imports;
mod names;
mod statements;
mod uses;
mod within;

pub(crate) use statements::{Read, read};
