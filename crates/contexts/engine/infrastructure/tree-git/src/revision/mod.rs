// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree at a fixed revision, read from its objects with no
//! checkout.
//!
//! `named.rs` finds the revision that a name names, and says why none is
//! found: a history that is cut, or a name that names nothing;
//! `objects.rs` reads an object by its id, on any thread; `listed.rs`
//! lists the revision's tree from its tree objects; and `fixed.rs` holds
//! the tree's type.

mod fixed;
mod listed;
mod named;
mod objects;

pub use fixed::FixedTree;
pub(crate) use fixed::fixed;
