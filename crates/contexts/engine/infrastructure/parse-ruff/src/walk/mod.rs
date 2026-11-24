// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's statements read into facts: `statements.rs` goes through them,
//! with the bodies and the guards that each stands in; `within.rs` names a
//! body and a guard, and `spelled.rs` says where a spelling of
//! `TYPE_CHECKING` holds; `imports.rs`, `definitions.rs` and `names.rs`
//! read what a statement imports, defines and lists; `uses.rs` finds where
//! a name is used while its module loads, with the names that a
//! comprehension keeps for itself in `own.rs`; and `shape.rs` names the few
//! shapes of an expression that the others tell apart.

mod definitions;
mod imports;
mod names;
mod own;
mod shape;
mod spelled;
mod statements;
mod uses;
mod within;

pub(crate) use statements::{Read, read};
